//! The desktop voice screen: microphone button, waveform, state,
//! transcript and pending approvals.

use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, SharedString, div, px, rgb};
use kai_application::voiceops::ConversationView;
use kai_domain::voiceops::{ApprovalStatus, Channel, Speaker, VoiceState};

use super::format::{self, Wave};
use super::widgets::{self, chip, panel, voice_colour};
use super::VoiceOpsView;
use crate::components::{Button, ButtonSize};
use crate::theme::Theme;

/// The transcript, speaker by speaker.
pub(super) fn transcript(theme: &Theme, c: Option<&ConversationView>, empty: &str) -> AnyElement {
    let Some(c) = c.filter(|c| !c.transcript.is_empty()) else {
        return widgets::note(theme, empty.to_owned()).into_any_element();
    };
    let mut list = div().flex().flex_col().gap_2();
    for (speaker, text) in c.transcript.iter().rev().take(40).rev() {
        let (who, colour, align_right) = match speaker {
            Speaker::User => ("You", theme.info, true),
            Speaker::Agent => ("Kiri", theme.accent, false),
            Speaker::System => ("", theme.faint, false),
        };
        if *speaker == Speaker::System {
            list = list.child(div().text_xs().text_color(rgb(colour)).child(text.clone()));
            continue;
        }
        list = list.child(
            div().flex().when(align_right, |d| d.justify_end()).child(
                div()
                    .max_w(px(560.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .bg(Theme::tint(colour, 0x1c))
                    .border_1()
                    .border_color(Theme::tint(colour, 0x40))
                    .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(rgb(colour)).child(who))
                    .child(div().text_sm().text_color(rgb(theme.text)).child(text.trim().to_owned())),
            ),
        );
    }
    list.into_any_element()
}

fn waveform(theme: &Theme, wave: &Wave, colour: u32) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(3.))
        .h(px(56.))
        .children(wave.bars(3.0, 52.0).into_iter().map(move |h| div().w(px(4.)).h(px(h)).rounded_full().bg(rgb(colour))))
}

impl VoiceOpsView {
    pub(super) fn voice(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let s = self.snapshot.as_ref().expect("rendered with a snapshot");
        let convo = s.desktop_conversation.as_ref().filter(|c| c.state != VoiceState::Ended);
        let active = convo.is_some();
        let state = convo.map_or(VoiceState::Ended, |c| c.state);
        let state_colour = if active { voice_colour(theme, state) } else { theme.faint };
        let available = s.desktop_audio_available && s.model.is_some();

        let mic = div()
            .id("voice-mic")
            .size(px(132.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(Theme::tint(state_colour, 0x99))
            .bg(Theme::tint(state_colour, if active { 0x30 } else { 0x14 }))
            .when(available, |d| d.cursor_pointer().hover(|d| d.bg(Theme::tint(state_colour, 0x40))))
            .on_click(cx.listener(move |v, _, _, cx| {
                if !available {
                    return;
                }
                if active {
                    v.run("Ending the voice session", cx, |svc| {
                        svc.stop_desktop_voice();
                        Ok("Voice session ended; pending approvals in it were cancelled".into())
                    });
                } else {
                    v.run("Connecting to Gemini Live", cx, |svc| {
                        svc.start_desktop_voice().map(|_| "Listening. Speak in Kannada, English, or both.".into())
                    });
                }
            }))
            .child(
                div()
                    .size(px(84.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(state_colour))
                    .text_color(rgb(theme.accent_text))
                    .text_2xl()
                    .child(if active { "■" } else { "🎙" }),
            );

        let status_line = if !s.desktop_audio_available {
            "Audio devices are not available in this build".to_owned()
        } else if s.model.is_none() {
            "Set GEMINI_API_KEY to talk to Kiri".to_owned()
        } else if active {
            match state {
                VoiceState::Connecting => "Connecting…",
                VoiceState::Listening => "Listening",
                VoiceState::Thinking => "Thinking",
                VoiceState::Speaking => "Speaking",
                VoiceState::Ended => "Ended",
            }
            .to_owned()
        } else {
            "Tap to talk".to_owned()
        };

        let context = match convo.and_then(|c| c.incident.as_ref()).and_then(|id| s.incidents.iter().find(|i| &i.id == id)) {
            Some(i) => format!("About incident: {} — {}", i.container_name, i.description),
            None if active => "General conversation (no open incident)".to_owned(),
            None => "Kiri attaches to the newest open incident when you start.".to_owned(),
        };

        let mut hero = div()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .p_6()
            .rounded_lg()
            .border_1()
            .border_color(rgb(theme.border))
            .bg(rgb(theme.surface))
            .child(mic)
            .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgb(state_colour)).child(status_line))
            .child(
                div()
                    .flex()
                    .gap_6()
                    .items_center()
                    .child(div().flex().flex_col().items_center().gap_1().child(waveform(theme, &self.wave_in, theme.info)).child(widgets::note(theme, "you")))
                    .child(div().flex().flex_col().items_center().gap_1().child(waveform(theme, &self.wave_out, theme.accent)).child(widgets::note(theme, "Kiri"))),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(chip(theme, "ಕನ್ನಡ · English · mixed", theme.accent))
                    .child(chip(theme, "Interrupt any time", theme.info)),
            )
            .child(widgets::note(theme, context));
        if let Some(e) = s.desktop_error.as_ref().filter(|_| !active) {
            hero = hero.child(chip(theme, e.clone(), theme.danger));
        }
        if let Some(c) = convo {
            let mut metrics = Vec::new();
            if let Some(ms) = c.first_response_ms {
                metrics.push(format!("first response {}", format::millis(ms)));
            }
            if let Some(ms) = c.last_response_ms {
                metrics.push(format!("last reply {}", format::millis(ms)));
            }
            if !metrics.is_empty() {
                hero = hero.child(widgets::note(theme, metrics.join(" · ")));
            }
        }

        // Pending approvals in this desktop conversation: explicit buttons.
        let mut approvals = panel(theme, "Pending approval");
        let pending: Vec<_> = s
            .approvals
            .iter()
            .filter(|a| a.status == ApprovalStatus::Pending && a.channel == Channel::Desktop && convo.is_some_and(|c| c.id == a.conversation_id))
            .collect();
        if pending.is_empty() {
            approvals = approvals.child(widgets::note(theme, "State-changing actions need your explicit yes. Kiri reads the exact action back first."));
        }
        for (n, a) in pending.into_iter().enumerate() {
            let (yes, no) = (a.id.clone(), a.id.clone());
            approvals = approvals
                .child(div().text_sm().text_color(rgb(theme.text)).child(a.readback.clone()))
                .child(widgets::note(theme, format!("expires {}", format::ago(a.expires_at, s.now).replace("ago", "").trim())))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new(SharedString::from(format!("approve-{n}")), "Approve")
                                .primary()
                                .size(ButtonSize::Sm)
                                .render(theme)
                                .on_click(cx.listener(move |v, _, _, cx| {
                                    let id = yes.clone();
                                    v.run("Approving", cx, move |svc| svc.decide_from_desktop(&id, true).map(|_| "Approved; Kiri is executing and verifying".into()));
                                })),
                        )
                        .child(
                            Button::new(SharedString::from(format!("deny-{n}")), "Deny")
                                .danger()
                                .size(ButtonSize::Sm)
                                .render(theme)
                                .on_click(cx.listener(move |v, _, _, cx| {
                                    let id = no.clone();
                                    v.run("Denying", cx, move |svc| svc.decide_from_desktop(&id, false).map(|_| "Denied; nothing was changed".into()));
                                })),
                        ),
                );
        }

        let conversation = panel(theme, "Conversation").child(transcript(
            theme,
            convo.or(s.desktop_conversation.as_ref()),
            "Say \"Kiri, server alli yenu problem ide?\" — Kiri answers from live Docker data.",
        ));

        div()
            .flex()
            .gap_4()
            .p_6()
            .items_start()
            .child(div().w(px(420.)).flex().flex_col().gap_4().child(hero).child(approvals))
            .child(div().flex_1().min_w(px(0.)).child(conversation))
            .into_any_element()
    }
}
