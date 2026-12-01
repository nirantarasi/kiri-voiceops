//! Kai's desktop audio adapter: the domain's [`AudioDevice`] port over cpal
//! (CoreAudio on macOS, WASAPI on Windows, ALSA on Linux).
//!
//! The microphone is captured at the device's own rate, mixed to mono PCM16
//! and sent in ~20 ms chunks (dropped, never queued, when the consumer is
//! behind). Playback resamples whatever arrives to the device rate into a
//! bounded queue that [`AudioStream::clear`] empties at once for barge-in.
//!
//! cpal streams cannot move between threads on every platform, so they
//! live on a thread of their own until the handle is dropped.

#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use kai_domain::voiceops::{AudioChunk, AudioDevice, AudioError, AudioStream};

/// Longest audio queued for playback (seconds); older audio is dropped.
const MAX_QUEUE_SECS: usize = 30;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Linear resampler that keeps its phase and last sample across chunks.
#[derive(Debug)]
pub struct Resampler {
    from: u32,
    to: u32,
    pos: f64,
    last: f32,
}

impl Resampler {
    pub fn new(from: u32, to: u32) -> Self {
        Self {
            from: from.max(1),
            to: to.max(1),
            pos: 0.0,
            last: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.pos = 0.0;
        self.last = 0.0;
    }

    /// `input` samples (−1..1) at `from` → samples at `to`.
    pub fn process(&mut self, input: &[f32]) -> Vec<f32> {
        if self.from == self.to {
            return input.to_vec();
        }
        let step = f64::from(self.from) / f64::from(self.to);
        let mut out = Vec::with_capacity(input.len() * self.to as usize / self.from as usize + 2);
        // Position is measured with the previous chunk's last sample at -1.
        let at = |i: isize| if i < 0 { self.last } else { input[i as usize] };
        while self.pos < input.len() as f64 {
            let base = self.pos.floor();
            let i = base as isize - 1;
            let frac = (self.pos - base) as f32;
            if i + 1 >= input.len() as isize {
                break;
            }
            let a = at(i);
            let b = at(i + 1);
            out.push(a + (b - a) * frac);
            self.pos += step;
        }
        self.pos -= input.len() as f64;
        if let Some(&l) = input.last() {
            self.last = l;
        }
        out
    }
}

/// Levels shared with the UI, as f32 bits.
#[derive(Debug, Default)]
struct Levels {
    input: AtomicU32,
    output: AtomicU32,
}

impl Levels {
    fn set(cell: &AtomicU32, v: f32) {
        // Fast attack, slow release, so the waveform reads well.
        let old = f32::from_bits(cell.load(Ordering::Relaxed));
        let next = if v > old { v } else { old * 0.85 + v * 0.15 };
        cell.store(next.to_bits(), Ordering::Relaxed);
    }
}

fn rms(x: &[f32]) -> f32 {
    if x.is_empty() {
        return 0.0;
    }
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

struct Playback {
    queue: Mutex<VecDeque<f32>>,
    resampler: Mutex<Option<Resampler>>,
    rate: u32,
}

struct Handle {
    playback: Arc<Playback>,
    levels: Arc<Levels>,
    /// Dropping it ends the device thread (and its streams).
    _stop: SyncSender<()>,
}

impl AudioStream for Handle {
    fn play(&self, chunk: AudioChunk) {
        let samples: Vec<f32> = chunk
            .samples
            .iter()
            .map(|&s| f32::from(s) / 32768.0)
            .collect();
        let resampled = {
            let mut r = lock(&self.playback.resampler);
            let r = r.get_or_insert_with(|| Resampler::new(chunk.sample_rate, self.playback.rate));
            if r.from != chunk.sample_rate {
                *r = Resampler::new(chunk.sample_rate, self.playback.rate);
            }
            r.process(&samples)
        };
        let mut q = lock(&self.playback.queue);
        q.extend(resampled);
        let max = self.playback.rate as usize * MAX_QUEUE_SECS;
        if q.len() > max {
            let excess = q.len() - max;
            q.drain(..excess);
        }
    }

    fn clear(&self) {
        lock(&self.playback.queue).clear();
        if let Some(r) = lock(&self.playback.resampler).as_mut() {
            r.reset();
        }
    }

    fn buffered_ms(&self) -> u64 {
        lock(&self.playback.queue).len() as u64 * 1000 / u64::from(self.playback.rate.max(1))
    }

    fn input_level(&self) -> f32 {
        f32::from_bits(self.levels.input.load(Ordering::Relaxed))
    }

    fn output_level(&self) -> f32 {
        f32::from_bits(self.levels.output.load(Ordering::Relaxed))
    }
}

/// The system's default microphone and speakers.
#[derive(Debug, Default)]
pub struct SystemAudio;

fn input_stream(
    device: &cpal::Device,
    mic: SyncSender<AudioChunk>,
    levels: Arc<Levels>,
) -> Result<cpal::Stream, AudioError> {
    let supported = device
        .default_input_config()
        .map_err(|e| AudioError(format!("no usable microphone ({e}); check microphone permission in System Settings → Privacy & Security")))?;
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let channels = usize::from(config.channels.max(1));
    let rate = config.sample_rate.0;
    let chunk_len = (rate / 50) as usize;
    let pending = Arc::new(Mutex::new(Vec::<i16>::with_capacity(chunk_len * 2)));
    let on_samples = move |mono: &mut dyn Iterator<Item = f32>| {
        let mut p = lock(&pending);
        let mut block = Vec::new();
        for s in mono {
            block.push(s);
            p.push((s.clamp(-1.0, 1.0) * 32767.0) as i16);
        }
        Levels::set(&levels.input, (rms(&block) * 4.0).min(1.0));
        while p.len() >= chunk_len {
            let rest = p.split_off(chunk_len);
            let samples = std::mem::replace(&mut *p, rest);
            // Behind: drop, never block the audio thread.
            let _ = mic.try_send(AudioChunk {
                sample_rate: rate,
                samples,
            });
        }
    };
    let err = |e| eprintln!("kai: microphone stream error: {e}");
    let stream = match format {
        SampleFormat::F32 => {
            let f = on_samples;
            device.build_input_stream(
                &config,
                move |data: &[f32], _| {
                    f(&mut data
                        .chunks(channels)
                        .map(|fr| fr.iter().sum::<f32>() / fr.len() as f32))
                },
                err,
                None,
            )
        }
        SampleFormat::I16 => {
            let f = on_samples;
            device.build_input_stream(
                &config,
                move |data: &[i16], _| {
                    f(&mut data.chunks(channels).map(|fr| {
                        fr.iter().map(|&s| f32::from(s) / 32768.0).sum::<f32>() / fr.len() as f32
                    }))
                },
                err,
                None,
            )
        }
        other => {
            return Err(AudioError(format!(
                "unsupported microphone sample format {other:?}"
            )));
        }
    }
    .map_err(|e| AudioError(format!("cannot open the microphone: {e}")))?;
    Ok(stream)
}

fn output_stream(
    device: &cpal::Device,
    playback: Arc<Playback>,
    levels: Arc<Levels>,
    config: StreamConfig,
    format: SampleFormat,
) -> Result<cpal::Stream, AudioError> {
    let channels = usize::from(config.channels.max(1));
    let fill = move |frames: usize, write: &mut dyn FnMut(usize, f32)| {
        let mut q = lock(&playback.queue);
        let mut block = Vec::with_capacity(frames);
        for frame in 0..frames {
            let s = q.pop_front().unwrap_or(0.0);
            block.push(s);
            for ch in 0..channels {
                write(frame * channels + ch, s);
            }
        }
        Levels::set(&levels.output, (rms(&block) * 4.0).min(1.0));
    };
    let err = |e| eprintln!("kai: speaker stream error: {e}");
    match format {
        SampleFormat::F32 => device.build_output_stream(
            &config,
            move |data: &mut [f32], _| fill(data.len() / channels, &mut |i, s| data[i] = s),
            err,
            None,
        ),
        SampleFormat::I16 => device.build_output_stream(
            &config,
            move |data: &mut [i16], _| {
                fill(data.len() / channels, &mut |i, s| {
                    data[i] = (s.clamp(-1.0, 1.0) * 32767.0) as i16
                })
            },
            err,
            None,
        ),
        other => {
            return Err(AudioError(format!(
                "unsupported speaker sample format {other:?}"
            )));
        }
    }
    .map_err(|e| AudioError(format!("cannot open the speakers: {e}")))
}

impl AudioDevice for SystemAudio {
    fn open(&self, mic: SyncSender<AudioChunk>) -> Result<Box<dyn AudioStream>, AudioError> {
        let (ready_tx, ready_rx) =
            sync_channel::<Result<(Arc<Playback>, Arc<Levels>), AudioError>>(1);
        let (stop_tx, stop_rx) = sync_channel::<()>(0);
        std::thread::Builder::new()
            .name("kiri-audio".into())
            .spawn(move || {
                let host = cpal::default_host();
                let opened = (|| {
                    let input = host
                        .default_input_device()
                        .ok_or_else(|| AudioError("no microphone found".into()))?;
                    let output = host
                        .default_output_device()
                        .ok_or_else(|| AudioError("no speakers found".into()))?;
                    let out_supported = output
                        .default_output_config()
                        .map_err(|e| AudioError(format!("no usable speakers: {e}")))?;
                    let out_format = out_supported.sample_format();
                    let out_config: StreamConfig = out_supported.into();
                    let levels = Arc::new(Levels::default());
                    let playback = Arc::new(Playback {
                        queue: Mutex::new(VecDeque::new()),
                        resampler: Mutex::new(None),
                        rate: out_config.sample_rate.0,
                    });
                    let in_stream = input_stream(&input, mic, levels.clone())?;
                    let out_stream = output_stream(
                        &output,
                        playback.clone(),
                        levels.clone(),
                        out_config,
                        out_format,
                    )?;
                    in_stream
                        .play()
                        .map_err(|e| AudioError(format!("cannot start the microphone: {e}")))?;
                    out_stream
                        .play()
                        .map_err(|e| AudioError(format!("cannot start the speakers: {e}")))?;
                    Ok((playback, levels, in_stream, out_stream))
                })();
                match opened {
                    Ok((playback, levels, in_stream, out_stream)) => {
                        let _ = ready_tx.send(Ok((playback, levels)));
                        // Parks until the handle is dropped.
                        let _ = stop_rx.recv();
                        drop(in_stream);
                        drop(out_stream);
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                    }
                }
            })
            .map_err(|e| AudioError(e.to_string()))?;
        let (playback, levels) = ready_rx
            .recv()
            .map_err(|_| AudioError("the audio thread stopped".into()))??;
        Ok(Box::new(Handle {
            playback,
            levels,
            _stop: stop_tx,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resampling_scales_length_and_keeps_continuity_across_chunks() {
        let mut r = Resampler::new(24_000, 48_000);
        let ramp: Vec<f32> = (0..480).map(|i| i as f32 / 480.0).collect();
        let mut out = r.process(&ramp[..240]);
        out.extend(r.process(&ramp[240..]));
        assert!((out.len() as i64 - 960).abs() <= 2, "{}", out.len());
        // A ramp stays monotonic: no jump at the chunk boundary.
        assert!(out.windows(2).all(|w| w[1] >= w[0] - 1e-6));
        let mut same = Resampler::new(48_000, 48_000);
        assert_eq!(same.process(&[0.5, 0.25]), [0.5, 0.25]);
    }

    #[test]
    fn levels_attack_fast_and_release_slowly() {
        let l = Levels::default();
        Levels::set(&l.input, 0.8);
        assert_eq!(f32::from_bits(l.input.load(Ordering::Relaxed)), 0.8);
        Levels::set(&l.input, 0.0);
        let after = f32::from_bits(l.input.load(Ordering::Relaxed));
        assert!(after > 0.6 && after < 0.8);
    }
}
