//! Kiri VoiceOps views: Dashboard, Voice, Phone and Incidents.
//!
//! A driving adapter like the rest of the UI: it renders the application's
//! [`VoiceOpsSnapshot`] and turns clicks into `VoiceOpsService` commands,
//! each on a background thread. What it shows comes from the services
//! (real Docker data, real call status, real transcripts), never from the
//! view itself.

mod dashboard;
pub mod format;
mod incidents;
mod phone;
mod voice;
mod widgets;

use std::sync::Arc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, SharedString, Task, Window, div, px, rgb};
use kai_application::voiceops::{VoiceOpsService, VoiceOpsSnapshot};
use kai_domain::voiceops::IncidentId;

use crate::theme::{Theme, ThemePreference};
use format::Wave;

/// A VoiceOps screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Voice,
    Phone,
    Incidents,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Self::Dashboard, Self::Voice, Self::Phone, Self::Incidents];

    pub fn label(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Voice => "Voice",
            Self::Phone => "Phone",
            Self::Incidents => "Incidents",
        }
    }
}

/// A command's result, shown until the next one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Flash {
    Ok(String),
    Err(String),
}

pub struct VoiceOpsView {
    service: Arc<VoiceOpsService>,
    theme: ThemePreference,
    snapshot: Option<VoiceOpsSnapshot>,
    tab: Tab,
    selected: Option<IncidentId>,
    busy: Option<&'static str>,
    flash: Option<Flash>,
    wave_in: Wave,
    wave_out: Wave,
    _poll: Task<()>,
}

impl std::fmt::Debug for VoiceOpsView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VoiceOpsView").field("tab", &self.tab).finish_non_exhaustive()
    }
}

impl VoiceOpsView {
    pub fn new(service: Arc<VoiceOpsService>, theme: ThemePreference, cx: &mut Context<Self>) -> Self {
        // Fast while a voice session runs (the waveform), slow otherwise.
        let poll = cx.spawn(async move |this, cx| {
            loop {
                let fast = this
                    .update(cx, |v, cx| v.tick(cx))
                    .unwrap_or(false);
                let wait = if fast { 80 } else { 700 };
                cx.background_executor().timer(Duration::from_millis(wait)).await;
                if this.update(cx, |_, _| ()).is_err() {
                    break;
                }
            }
        });
        Self {
            service,
            theme,
            snapshot: None,
            tab: Tab::Dashboard,
            selected: None,
            busy: None,
            flash: None,
            wave_in: Wave::new(24),
            wave_out: Wave::new(24),
            _poll: poll,
        }
    }

    pub fn set_theme(&mut self, theme: ThemePreference, cx: &mut Context<Self>) {
        self.theme = theme;
        cx.notify();
    }

    pub fn tab(&self) -> Tab {
        self.tab
    }

    pub fn show_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = tab;
        cx.notify();
    }

    /// Re-reads the snapshot; repaints only when something changed.
    /// Returns whether a fast refresh is wanted.
    fn tick(&mut self, cx: &mut Context<Self>) -> bool {
        let snap = self.service.snapshot();
        let voice_live = snap.desktop_conversation.as_ref().is_some_and(|c| c.state != kai_domain::voiceops::VoiceState::Ended);
        if voice_live {
            self.wave_in.push(snap.levels.input);
            self.wave_out.push(snap.levels.output);
        }
        let changed = self.snapshot.as_ref().is_none_or(|old| {
            // The clock alone is not a change worth a repaint while idle.
            let mut a = old.clone();
            a.now = snap.now;
            a != snap
        });
        let phone_live = snap.phone_conversation.is_some();
        self.snapshot = Some(snap);
        if changed || voice_live || phone_live {
            cx.notify();
        }
        voice_live || phone_live
    }

    /// Runs a blocking service command off the UI thread.
    fn run(
        &mut self,
        label: &'static str,
        cx: &mut Context<Self>,
        command: impl FnOnce(&VoiceOpsService) -> Result<String, String> + Send + 'static,
    ) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(label);
        self.flash = None;
        cx.notify();
        let service = self.service.clone();
        cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { command(&service) }).await;
            let _ = this.update(cx, |v, cx| {
                v.busy = None;
                v.flash = Some(match result {
                    Ok(m) => Flash::Ok(m),
                    Err(e) => Flash::Err(e),
                });
                v.tick(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn header(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let snap = self.snapshot.as_ref();
        let chips = div()
            .flex()
            .gap_2()
            .flex_wrap()
            .children(snap.map(|s| widgets::connection_chips(theme, s)).unwrap_or_default());
        let mut tabs = div().flex().gap_1();
        for tab in Tab::ALL {
            let active = self.tab == tab;
            let count = snap.and_then(|s| match tab {
                Tab::Incidents => Some(s.incidents.iter().filter(|i| i.is_open()).count()).filter(|n| *n > 0),
                _ => None,
            });
            tabs = tabs.child(
                div()
                    .id(SharedString::from(format!("voiceops-tab-{}", tab.label())))
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_3()
                    .py(px(5.))
                    .rounded_md()
                    .text_sm()
                    .cursor_pointer()
                    .text_color(rgb(if active { theme.text } else { theme.muted }))
                    .when(active, |d| d.bg(rgb(theme.surface_hover)).font_weight(FontWeight::MEDIUM))
                    .hover(|d| d.bg(rgb(theme.surface_hover)))
                    .on_click(cx.listener(move |v, _, _, cx| v.show_tab(tab, cx)))
                    .child(tab.label())
                    .children(count.map(|n| {
                        div()
                            .px(px(6.))
                            .rounded_full()
                            .text_xs()
                            .bg(rgb(theme.danger))
                            .text_color(rgb(theme.danger_text))
                            .child(n.to_string())
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .px_6()
            .pt_5()
            .pb_3()
            .border_b_1()
            .border_color(rgb(theme.border))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_start()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(div().size(px(10.)).rounded_full().bg(rgb(theme.accent)))
                                    .child(div().text_xl().font_weight(FontWeight::BOLD).text_color(rgb(theme.text)).child("Kiri VoiceOps")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.muted))
                                    .child("Your server breaks. Kiri calls you. You talk. Kiri fixes it."),
                            ),
                    )
                    .child(chips),
            )
            .child(tabs)
    }

    fn flash_bar(&self, theme: &Theme) -> Option<AnyElement> {
        let (text, colour) = match (&self.busy, &self.flash) {
            (Some(label), _) => (format!("{label}…"), theme.info),
            (None, Some(Flash::Ok(m))) => (m.clone(), theme.ok),
            (None, Some(Flash::Err(m))) => (m.clone(), theme.danger),
            (None, None) => return None,
        };
        Some(
            div()
                .mx_6()
                .mt_3()
                .px_3()
                .py_2()
                .rounded_md()
                .text_sm()
                .bg(Theme::tint(colour, 0x22))
                .border_1()
                .border_color(Theme::tint(colour, 0x66))
                .text_color(rgb(theme.text))
                .child(text)
                .into_any_element(),
        )
    }
}

impl Render for VoiceOpsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.resolve(window.appearance());
        let body: AnyElement = match &self.snapshot {
            None => div()
                .p_6()
                .text_sm()
                .text_color(rgb(theme.muted))
                .child("Starting Kiri VoiceOps…")
                .into_any_element(),
            Some(_) => match self.tab {
                Tab::Dashboard => self.dashboard(&theme, cx),
                Tab::Voice => self.voice(&theme, cx),
                Tab::Phone => self.phone(&theme, cx),
                Tab::Incidents => self.incidents(&theme, cx),
            },
        };
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(theme.bg))
            .child(self.header(&theme, cx))
            .children(self.flash_bar(&theme))
            .child(
                div()
                    .id("voiceops-body")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .child(body),
            )
    }
}
