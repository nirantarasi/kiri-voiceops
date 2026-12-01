//! What the VoiceOps views show, decided without GPUI: health, timeline
//! progress, durations, metric labels and the waveform history.

use std::collections::VecDeque;
use std::time::{Duration, SystemTime};

use kai_application::voiceops::VoiceOpsSnapshot;
use kai_domain::voiceops::{Incident, IncidentStage, Severity};

/// Overall infrastructure health, worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    Unreachable,
    Critical,
    Degraded,
    Healthy,
}

impl Health {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unreachable => "Docker unreachable",
            Self::Critical => "Critical",
            Self::Degraded => "Degraded",
            Self::Healthy => "Healthy",
        }
    }
}

pub fn health(s: &VoiceOpsSnapshot) -> Health {
    if s.infra.checked_at.is_some() && !s.infra.engine_reachable {
        return Health::Unreachable;
    }
    let open: Vec<&Incident> = s.incidents.iter().filter(|i| i.is_open()).collect();
    if open.iter().any(|i| i.severity == Severity::Critical) {
        Health::Critical
    } else if !open.is_empty() || !s.infra.unhealthy.is_empty() || !s.infra.restarting.is_empty() {
        Health::Degraded
    } else {
        Health::Healthy
    }
}

/// One step of the action timeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub stage: IncidentStage,
    pub reached_at: Option<SystemTime>,
    pub current: bool,
}

/// The pipeline DETECTED → … → RECOVERED, marking what was reached.
pub fn steps(i: &Incident) -> Vec<Step> {
    IncidentStage::PIPELINE
        .iter()
        .map(|&stage| {
            let reached_at = i.timeline.iter().rev().find(|e| e.stage == stage).map(|e| e.at);
            let current = i.stage == stage || (stage == IncidentStage::Investigating && i.stage == IncidentStage::Investigated);
            Step {
                stage,
                reached_at: reached_at.or_else(|| {
                    // "Investigated" completes the Investigating step.
                    (stage == IncidentStage::Investigating)
                        .then(|| i.reached(IncidentStage::Investigated))
                        .flatten()
                }),
                current,
            }
        })
        .collect()
}

pub fn millis(ms: u64) -> String {
    if ms < 1000 {
        format!("{ms} ms")
    } else if ms < 60_000 {
        format!("{:.1} s", ms as f64 / 1000.0)
    } else {
        format!("{}m {:02}s", ms / 60_000, (ms % 60_000) / 1000)
    }
}

pub fn seconds(secs: u64) -> String {
    if secs < 60 {
        format!("{secs}s")
    } else if secs < 3600 {
        format!("{}m {:02}s", secs / 60, secs % 60)
    } else {
        format!("{}h {:02}m", secs / 3600, (secs % 3600) / 60)
    }
}

/// "12s ago", "5m ago", "3h ago", "2d ago".
pub fn ago(t: SystemTime, now: SystemTime) -> String {
    let s = now.duration_since(t).unwrap_or(Duration::ZERO).as_secs();
    match s {
        0..=4 => "just now".into(),
        5..=59 => format!("{s}s ago"),
        60..=3599 => format!("{}m ago", s / 60),
        3600..=86_399 => format!("{}h ago", s / 3600),
        _ => format!("{}d ago", s / 86_400),
    }
}

/// Human names for the measurements the services record.
pub fn metric_label(name: &str) -> &str {
    match name {
        "detection" => "Docker event → detection",
        "investigation" => "Investigation",
        "call_initiation" => "Detection → call placed",
        "call_connection" => "Call placed → answered",
        "voice_first_response" => "Gemini first response",
        "voice_response_latency" => "Audio round trip (speech end → reply)",
        "last_tool_latency" => "Last tool execution",
        "approval_wait" => "Approval wait",
        "recovery" => "Docker recovery (incl. verification)",
        "resolution" => "Overall resolution",
        other => other,
    }
}

/// The last `n` levels, for the waveform; newest at the end.
#[derive(Clone, Debug, PartialEq)]
pub struct Wave {
    levels: VecDeque<f32>,
    cap: usize,
}

impl Wave {
    pub fn new(cap: usize) -> Self {
        Self {
            levels: VecDeque::from(vec![0.0; cap]),
            cap,
        }
    }

    pub fn push(&mut self, level: f32) {
        if self.levels.len() == self.cap {
            self.levels.pop_front();
        }
        self.levels.push_back(level.clamp(0.0, 1.0));
    }

    /// Bar heights in `min..=max` pixels.
    pub fn bars(&self, min: f32, max: f32) -> Vec<f32> {
        self.levels
            .iter()
            .map(|l| min + (max - min) * l.sqrt())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kai_domain::ContainerId;
    use kai_domain::voiceops::IncidentId;

    fn incident() -> Incident {
        Incident::open(
            IncidentId::new("inc-1").unwrap(),
            ContainerId::new("pay").unwrap(),
            "pay".into(),
            Severity::Critical,
            "loop".into(),
            vec![],
            SystemTime::UNIX_EPOCH,
        )
    }

    #[test]
    fn timeline_marks_reached_and_current_steps() {
        let mut i = incident();
        let t = SystemTime::UNIX_EPOCH + Duration::from_secs(3);
        i.advance(IncidentStage::Investigating, t, "").unwrap();
        i.advance(IncidentStage::Investigated, t, "").unwrap();
        let s = steps(&i);
        assert_eq!(s.len(), 8);
        assert!(s[0].reached_at.is_some());
        assert_eq!(s[1].reached_at, Some(t));
        assert!(s[1].current, "investigated completes the investigating step");
        assert!(s[2].reached_at.is_none());
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(millis(850), "850 ms");
        assert_eq!(millis(4200), "4.2 s");
        assert_eq!(millis(125_000), "2m 05s");
        assert_eq!(seconds(75), "1m 15s");
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(10_000);
        assert_eq!(ago(now - Duration::from_secs(90), now), "1m ago");
        assert_eq!(ago(now, now), "just now");
    }

    #[test]
    fn waveform_keeps_a_fixed_window() {
        let mut w = Wave::new(4);
        for l in [1.0, 0.25, 2.0] {
            w.push(l);
        }
        assert_eq!(w.bars(2.0, 10.0), [2.0, 10.0, 6.0, 10.0]);
    }
}
