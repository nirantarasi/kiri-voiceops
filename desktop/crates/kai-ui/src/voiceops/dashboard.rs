//! The VoiceOps dashboard: health, counts, incidents, connections, audit.

use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, SharedString, div, px, rgb};

use super::format::{self, Health};
use super::widgets::{self, chip, panel, row, severity_colour, stage_colour, stat, tag};
use super::{Tab, VoiceOpsView};
use crate::theme::Theme;

impl VoiceOpsView {
    pub(super) fn dashboard(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let s = self.snapshot.as_ref().expect("rendered with a snapshot");
        let health = format::health(s);
        let health_colour = match health {
            Health::Healthy => theme.ok,
            Health::Degraded => theme.warn,
            Health::Critical | Health::Unreachable => theme.danger,
        };
        let open: Vec<_> = s.incidents.iter().filter(|i| i.is_open()).collect();
        let stats = div()
            .flex()
            .flex_wrap()
            .gap_3()
            .child(stat(
                theme,
                "Infrastructure",
                health.label(),
                health_colour,
                if s.infra.engine_reachable { "from live Docker state".to_owned() } else { s.infra.engine_note.clone() },
            ))
            .child(stat(
                theme,
                "Running",
                format!("{} / {}", s.infra.running, s.infra.total),
                theme.text,
                "containers running / total",
            ))
            .child(stat(
                theme,
                "Unhealthy",
                (s.infra.unhealthy.len() + s.infra.restarting.len()).to_string(),
                if s.infra.unhealthy.is_empty() && s.infra.restarting.is_empty() { theme.ok } else { theme.warn },
                {
                    let names: Vec<&str> = s.infra.unhealthy.iter().chain(&s.infra.restarting).map(String::as_str).collect();
                    if names.is_empty() { "none".to_owned() } else { names.join(", ") }
                },
            ))
            .child(stat(
                theme,
                "Active incidents",
                open.len().to_string(),
                if open.is_empty() { theme.ok } else { theme.danger },
                format!("{} total recorded", s.incidents.len()),
            ));

        let mut incidents = panel(theme, "Recent incidents");
        if s.incidents.is_empty() {
            incidents = incidents.child(widgets::note(theme, "No incidents yet. Kiri is watching Docker events; failures appear here as they happen."));
        }
        for (n, i) in s.incidents.iter().take(8).enumerate() {
            let id = i.id.clone();
            incidents = incidents.child(
                div()
                    .id(SharedString::from(format!("dash-incident-{n}")))
                    .flex()
                    .items_center()
                    .gap_3()
                    .p_2()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(theme.surface_hover)))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.selected = Some(id.clone());
                        v.show_tab(Tab::Incidents, cx);
                    }))
                    .child(tag(i.severity.label(), severity_colour(theme, i.severity)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .child(div().text_sm().font_weight(FontWeight::MEDIUM).text_color(rgb(theme.text)).truncate().child(i.container_name.clone()))
                            .child(div().text_xs().text_color(rgb(theme.muted)).truncate().child(i.description.clone())),
                    )
                    .child(tag(i.stage.label(), stage_colour(theme, i.stage)))
                    .child(div().text_xs().text_color(rgb(theme.faint)).child(format::ago(i.detected_at, s.now))),
            );
        }

        let mut connections = panel(theme, "Connections");
        connections = connections
            .child(row(
                theme,
                "Docker events",
                if s.monitor.following_events {
                    format!("following · {} events seen", s.monitor.events_seen)
                } else {
                    s.monitor.last_error.clone().unwrap_or_else(|| "connecting".into())
                },
            ))
            .child(row(theme, "Voice model", s.model.clone().unwrap_or_else(|| "not configured (GEMINI_API_KEY)".into())))
            .child(row(
                theme,
                "Desktop voice",
                match &s.desktop_conversation {
                    Some(c) => c.state.label().to_owned(),
                    None if s.desktop_audio_available => "ready".into(),
                    None => "no audio device support".into(),
                },
            ))
            .child(row(
                theme,
                "Phone",
                if !s.calls_configured {
                    "not configured".to_owned()
                } else {
                    format!("{} · owner {}", if s.calls_enabled { "calls on" } else { "calls off" }, s.owner_phone_masked.clone().unwrap_or_default())
                },
            ));
        for w in &s.config_warnings {
            connections = connections.child(chip(theme, w.clone(), theme.warn));
        }

        let mut audit = panel(theme, "Audit trail");
        if s.audit.is_empty() {
            audit = audit.child(widgets::note(theme, "Every detection, call, tool call, approval and action is recorded here."));
        }
        for e in s.audit.iter().take(14) {
            audit = audit.child(
                div()
                    .flex()
                    .gap_2()
                    .text_xs()
                    .child(div().w(px(64.)).text_color(rgb(theme.faint)).child(format::ago(e.at, s.now)))
                    .child(div().w(px(150.)).text_color(rgb(theme.accent)).child(e.kind.code()))
                    .child(div().flex_1().min_w(px(0.)).text_color(rgb(theme.muted)).truncate().child(e.detail.clone())),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .child(stats)
            .child(
                div()
                    .flex()
                    .gap_4()
                    .items_start()
                    .child(div().flex_1().min_w(px(0.)).child(incidents))
                    .child(div().w(px(340.)).flex().flex_col().gap_4().child(connections)),
            )
            .child(audit)
            .into_any_element()
    }
}
