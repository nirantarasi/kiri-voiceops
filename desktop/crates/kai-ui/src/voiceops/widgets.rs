//! Small building blocks shared by the VoiceOps screens.

use gpui::prelude::*;
use gpui::{AnyElement, Div, FontWeight, SharedString, div, px, rgb};
use kai_application::voiceops::VoiceOpsSnapshot;
use kai_domain::voiceops::{CallStatus, IncidentStage, Severity, VoiceState};

use crate::components::status_dot;
use crate::theme::Theme;

pub fn severity_colour(theme: &Theme, s: Severity) -> u32 {
    match s {
        Severity::Critical => theme.danger,
        Severity::Warning => theme.warn,
        Severity::Info => theme.info,
    }
}

pub fn stage_colour(theme: &Theme, s: IncidentStage) -> u32 {
    match s {
        IncidentStage::Recovered | IncidentStage::Resolved => theme.ok,
        IncidentStage::RecoveryFailed => theme.danger,
        IncidentStage::Dismissed => theme.faint,
        IncidentStage::ApprovalRequested | IncidentStage::Approved => theme.accent,
        IncidentStage::Executing | IncidentStage::Verifying => theme.info,
        _ => theme.warn,
    }
}

pub fn call_colour(theme: &Theme, s: &CallStatus) -> u32 {
    match s {
        CallStatus::InProgress => theme.ok,
        CallStatus::Completed => theme.muted,
        CallStatus::Busy | CallStatus::NoAnswer | CallStatus::Failed(_) | CallStatus::Canceled => theme.danger,
        _ => theme.info,
    }
}

pub fn voice_colour(theme: &Theme, s: VoiceState) -> u32 {
    match s {
        VoiceState::Listening => theme.ok,
        VoiceState::Thinking => theme.warn,
        VoiceState::Speaking => theme.accent,
        VoiceState::Connecting => theme.info,
        VoiceState::Ended => theme.faint,
    }
}

/// A rounded label with a dot.
pub fn chip(theme: &Theme, label: impl Into<SharedString>, colour: u32) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .px_2()
        .py(px(3.))
        .rounded_full()
        .border_1()
        .border_color(Theme::tint(colour, 0x55))
        .bg(Theme::tint(colour, 0x14))
        .text_xs()
        .text_color(rgb(theme.text))
        .child(status_dot(colour))
        .child(label.into())
}

/// A solid tag (severity, stage).
pub fn tag(label: impl Into<SharedString>, colour: u32) -> Div {
    div()
        .px(px(7.))
        .py(px(1.))
        .rounded_md()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .bg(Theme::tint(colour, 0x26))
        .text_color(rgb(colour))
        .child(label.into())
}

/// The status chips in the header: Docker, Gemini, desktop voice, phone.
pub fn connection_chips(theme: &Theme, s: &VoiceOpsSnapshot) -> Vec<AnyElement> {
    let docker = if s.monitor.following_events {
        chip(theme, "Docker monitoring", theme.ok)
    } else if s.infra.checked_at.is_some() && !s.infra.engine_reachable {
        chip(theme, "Docker unreachable", theme.danger)
    } else {
        chip(theme, "Docker connecting", theme.warn)
    };
    let gemini = match &s.model {
        Some(m) => chip(theme, m.clone(), theme.ok),
        None => chip(theme, "Gemini not configured", theme.faint),
    };
    let voice = match &s.desktop_conversation {
        Some(c) if c.state != VoiceState::Ended => chip(theme, format!("Voice · {}", c.state.label()), voice_colour(theme, c.state)),
        _ => chip(theme, "Voice idle", theme.faint),
    };
    let phone = if !s.calls_configured {
        chip(theme, "Phone not configured", theme.faint)
    } else if let Some(call) = s.calls.iter().find(|c| !c.status.is_final()) {
        chip(theme, format!("Call {}", call.status.label()), call_colour(theme, &call.status))
    } else if s.calls_enabled {
        chip(theme, "Phone calls on", theme.ok)
    } else {
        chip(theme, "Phone calls off", theme.warn)
    };
    vec![docker.into_any_element(), gemini.into_any_element(), voice.into_any_element(), phone.into_any_element()]
}

/// A big number with a caption.
pub fn stat(theme: &Theme, caption: &str, value: impl Into<SharedString>, colour: u32, detail: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .flex_1()
        .min_w(px(150.))
        .p_4()
        .rounded_lg()
        .border_1()
        .border_color(rgb(theme.border))
        .bg(rgb(theme.surface))
        .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(rgb(theme.muted)).child(caption.to_uppercase()))
        .child(div().text_2xl().font_weight(FontWeight::BOLD).text_color(rgb(colour)).child(value.into()))
        .child(div().text_xs().text_color(rgb(theme.faint)).truncate().child(detail.into()))
}

/// A titled panel.
pub fn panel(theme: &Theme, title: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded_lg()
        .border_1()
        .border_color(rgb(theme.border))
        .bg(rgb(theme.surface))
        .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(rgb(theme.muted)).child(title.to_uppercase()))
}

/// A label and a value on one line.
pub fn row(theme: &Theme, label: impl Into<SharedString>, value: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .justify_between()
        .gap_4()
        .text_sm()
        .child(div().text_color(rgb(theme.muted)).child(label.into()))
        .child(div().text_color(rgb(theme.text)).truncate().child(value.into()))
}

/// Muted explanatory text.
pub fn note(theme: &Theme, text: impl Into<SharedString>) -> Div {
    div().text_xs().text_color(rgb(theme.faint)).child(text.into())
}

/// A bullet line.
pub fn bullet(theme: &Theme, text: impl Into<SharedString>, colour: u32) -> Div {
    div()
        .flex()
        .gap_2()
        .items_start()
        .text_sm()
        .child(div().mt(px(6.)).child(status_dot(colour)))
        .child(div().flex_1().min_w(px(0.)).text_color(rgb(theme.text)).child(text.into()))
}

/// Monospace lines (logs).
pub fn code_block(theme: &Theme, lines: &[String]) -> Div {
    div()
        .flex()
        .flex_col()
        .p_3()
        .rounded_md()
        .bg(rgb(theme.bg))
        .border_1()
        .border_color(rgb(theme.border))
        .text_xs()
        .font_family("Menlo")
        .text_color(rgb(theme.muted))
        .children(lines.iter().map(|l| div().child(l.clone())))
}
