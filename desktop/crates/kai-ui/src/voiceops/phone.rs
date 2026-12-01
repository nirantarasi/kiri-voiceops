//! The phone operations screen: calling on/off, owner number, test call,
//! the active call with its live transcript, and call history.

use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, SharedString, div, px, rgb};

use super::VoiceOpsView;
use super::format;
use super::voice::transcript;
use super::widgets::{self, call_colour, panel, row, tag};
use crate::components::{Button, ButtonSize};
use crate::theme::Theme;

impl VoiceOpsView {
    pub(super) fn phone(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let s = self.snapshot.as_ref().expect("rendered with a snapshot");
        let enabled = s.calls_enabled;

        let mut settings = panel(theme, "Phone calling")
            .child(row(theme, "Calling", if enabled { "enabled" } else { "disabled" }))
            .child(row(theme, "Owner number", s.owner_phone_masked.clone().unwrap_or_else(|| "not set (KIRI_OWNER_PHONE_NUMBER)".into())))
            .child(row(theme, "Provider", s.telephony.clone()))
            .child(widgets::note(
                theme,
                "Kiri calls only for incidents at or above the configured severity, respects the cooldown, and retries a limited number of times.",
            ));
        if !s.calls_configured {
            settings = settings.child(
                div()
                    .p_2()
                    .rounded_md()
                    .text_xs()
                    .bg(Theme::tint(theme.warn, 0x18))
                    .border_1()
                    .border_color(Theme::tint(theme.warn, 0x55))
                    .text_color(rgb(theme.text))
                    .child("To place calls, set TWILIO_ACCOUNT_SID, TWILIO_AUTH_TOKEN, TWILIO_PHONE_NUMBER, KIRI_PUBLIC_BASE_URL and KIRI_OWNER_PHONE_NUMBER (see docs/voiceops.md)."),
            );
        }
        settings = settings.child(
            div()
                .flex()
                .gap_2()
                .pt_1()
                .child(
                    Button::new(
                        "phone-toggle",
                        if enabled {
                            "Turn calls off"
                        } else {
                            "Turn calls on"
                        },
                    )
                    .variant(if enabled {
                        crate::components::ButtonVariant::Secondary
                    } else {
                        crate::components::ButtonVariant::Primary
                    })
                    .size(ButtonSize::Sm)
                    .disabled(!s.calls_configured)
                    .render(theme)
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.run("Updating", cx, move |svc| {
                            svc.set_calls_enabled(!enabled);
                            Ok(format!(
                                "Phone calls {}",
                                if enabled { "off" } else { "on" }
                            ))
                        });
                    })),
                )
                .child(
                    Button::new("phone-test", "Test call")
                        .size(ButtonSize::Sm)
                        .disabled(!s.calls_configured)
                        .render(theme)
                        .on_click(cx.listener(|v, _, _, cx| {
                            v.run("Placing a test call", cx, |svc| {
                                svc.test_call().map(|id| {
                                    format!("Test call {id} requested; its status follows below")
                                })
                            });
                        })),
                ),
        );

        let mut active = panel(theme, "Current call");
        match s.calls.iter().find(|c| !c.status.is_final()) {
            None => active = active.child(widgets::note(theme, "No call in progress.")),
            Some(c) => {
                let call_id = c.id.clone();
                let duration = c
                    .duration_secs(s.now)
                    .map(format::seconds)
                    .unwrap_or_else(|| "not answered yet".into());
                active = active
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(tag(c.status.label(), call_colour(theme, &c.status)))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(theme.text))
                                    .child(format!("to {} · attempt {}", c.to_masked, c.attempt)),
                            ),
                    )
                    .child(row(theme, "Duration", duration))
                    .children(
                        c.incident_id
                            .as_ref()
                            .and_then(|id| s.incidents.iter().find(|i| &i.id == id))
                            .map(|i| {
                                row(
                                    theme,
                                    "Incident",
                                    format!("{} — {}", i.container_name, i.description),
                                )
                            }),
                    )
                    .child(
                        Button::new("phone-hangup", "End call")
                            .danger()
                            .size(ButtonSize::Sm)
                            .render(theme)
                            .on_click(cx.listener(move |v, _, _, cx| {
                                let id = call_id.clone();
                                v.run("Ending the call", cx, move |svc| {
                                    svc.hang_up(&id);
                                    Ok("Hang-up requested; the status will update from Twilio"
                                        .into())
                                });
                            })),
                    );
                if let Some(conv) = &s.phone_conversation {
                    active = active
                        .child(
                            div()
                                .pt_2()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.muted))
                                .child(format!("LIVE · {}", conv.state.label().to_uppercase())),
                        )
                        .child(transcript(
                            theme,
                            Some(conv),
                            "Waiting for the first words…",
                        ));
                }
            }
        }

        let mut history = panel(theme, "Call history");
        if s.calls.is_empty() {
            history = history.child(widgets::note(theme, "No calls yet."));
        }
        for (n, c) in s.calls.iter().take(25).enumerate() {
            let incident = c
                .incident_id
                .as_ref()
                .and_then(|id| s.incidents.iter().find(|i| &i.id == id))
                .map_or_else(|| "test call".to_owned(), |i| i.container_name.clone());
            history = history.child(
                div()
                    .id(SharedString::from(format!("call-row-{n}")))
                    .flex()
                    .items_center()
                    .gap_3()
                    .py_1()
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .text_sm()
                    .child(
                        div()
                            .w(px(80.))
                            .text_xs()
                            .text_color(rgb(theme.faint))
                            .child(format::ago(c.requested_at, s.now)),
                    )
                    .child(
                        div()
                            .w(px(130.))
                            .child(tag(c.status.label(), call_colour(theme, &c.status))),
                    )
                    .child(
                        div()
                            .w(px(70.))
                            .text_color(rgb(theme.muted))
                            .child(format!("#{}", c.attempt)),
                    )
                    .child(
                        div().w(px(80.)).text_color(rgb(theme.muted)).child(
                            c.duration_secs(s.now)
                                .map(format::seconds)
                                .unwrap_or_else(|| "—".into()),
                        ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .text_color(rgb(theme.text))
                            .child(incident),
                    )
                    .children(c.failure.clone().map(|f| {
                        div()
                            .text_xs()
                            .text_color(rgb(theme.danger))
                            .truncate()
                            .child(f)
                    })),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .child(
                div()
                    .flex()
                    .gap_4()
                    .items_start()
                    .child(div().w(px(380.)).child(settings))
                    .child(div().flex_1().min_w(px(0.)).child(active)),
            )
            .child(history)
            .into_any_element()
    }
}
