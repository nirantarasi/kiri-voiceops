//! Incidents: the list, and one incident's details with its action
//! timeline, investigation, logs, approvals, restrictions and metrics.

use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, SharedString, div, px, rgb};
use kai_domain::voiceops::{ApprovalStatus, Incident, IncidentStage, RecoveryStatus};

use super::VoiceOpsView;
use super::format;
use super::widgets::{self, bullet, code_block, panel, row, severity_colour, stage_colour, tag};
use crate::components::status_dot;
use crate::components::{Button, ButtonSize};
use crate::theme::Theme;

fn timeline(theme: &Theme, i: &Incident) -> impl IntoElement {
    let mut line = div().flex().items_start().gap_1();
    let failed = i.stage == IncidentStage::RecoveryFailed;
    for (n, step) in format::steps(i).into_iter().enumerate() {
        let reached = step.reached_at.is_some();
        let colour = if failed && step.stage == IncidentStage::Recovered {
            theme.danger
        } else if reached {
            stage_colour(theme, step.stage)
        } else {
            theme.faint
        };
        let label = if failed && step.stage == IncidentStage::Recovered {
            "RECOVERY FAILED"
        } else {
            step.stage.label()
        };
        if n > 0 {
            line = line.child(div().mt(px(9.)).w(px(14.)).h(px(2.)).bg(rgb(if reached {
                colour
            } else {
                theme.border
            })));
        }
        line = line.child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .w(px(84.))
                .child(
                    div()
                        .size(px(20.))
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(colour))
                        .bg(if reached {
                            Theme::tint(colour, 0x55)
                        } else {
                            Theme::tint(colour, 0)
                        })
                        .when(step.current, |d| d.border_color(rgb(theme.text))),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(if step.current {
                            FontWeight::BOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(rgb(if reached { theme.text } else { theme.faint }))
                        .child(label),
                ),
        );
    }
    line
}

impl VoiceOpsView {
    pub(super) fn incidents(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let s = self.snapshot.as_ref().expect("rendered with a snapshot");
        let selected = self
            .selected
            .as_ref()
            .and_then(|id| s.incidents.iter().find(|i| &i.id == id))
            .or_else(|| s.incidents.first());

        let mut list = div().flex().flex_col().gap_1();
        if s.incidents.is_empty() {
            list = list.child(widgets::note(theme, "No incidents recorded."));
        }
        for (n, i) in s.incidents.iter().enumerate() {
            let id = i.id.clone();
            let active = selected.is_some_and(|x| x.id == i.id);
            list = list.child(
                div()
                    .id(SharedString::from(format!("incident-{n}")))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_2()
                    .rounded_md()
                    .cursor_pointer()
                    .when(active, |d| d.bg(rgb(theme.surface_hover)))
                    .hover(|d| d.bg(rgb(theme.surface_hover)))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.selected = Some(id.clone());
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(status_dot(severity_colour(theme, i.severity)))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text))
                                    .truncate()
                                    .child(i.container_name.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .text_xs()
                            .child(
                                div()
                                    .text_color(rgb(stage_colour(theme, i.stage)))
                                    .child(i.stage.label()),
                            )
                            .child(
                                div()
                                    .text_color(rgb(theme.faint))
                                    .child(format::ago(i.detected_at, s.now)),
                            ),
                    ),
            );
        }
        let list_panel = div()
            .w(px(260.))
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(rgb(theme.border))
            .bg(rgb(theme.surface))
            .child(list);

        let detail: AnyElement = match selected {
            None => div().into_any_element(),
            Some(i) => self.incident_detail(theme, i, cx),
        };
        div()
            .flex()
            .gap_4()
            .p_6()
            .items_start()
            .child(list_panel)
            .child(div().flex_1().min_w(px(0.)).child(detail))
            .into_any_element()
    }

    fn incident_detail(&self, theme: &Theme, i: &Incident, cx: &mut Context<Self>) -> AnyElement {
        let s = self.snapshot.as_ref().expect("rendered with a snapshot");
        let open = i.is_open();
        let (call_id, redo_id, dismiss_id) = (i.id.clone(), i.id.clone(), i.id.clone());

        let header = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(tag(i.severity.label(), severity_colour(theme, i.severity)))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme.text))
                            .child(i.container_name.clone()),
                    )
                    .child(tag(i.stage.label(), stage_colour(theme, i.stage))),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(theme.muted))
                    .child(i.description.clone()),
            )
            .child(
                div()
                    .flex()
                    .gap_4()
                    .text_xs()
                    .text_color(rgb(theme.faint))
                    .child(format!("detected {}", format::ago(i.detected_at, s.now)))
                    .child(format!("restart count {}", i.restart_count))
                    .child(format!("owner: {}", i.notification.label()))
                    .child(format!("recovery: {}", i.recovery.label())),
            )
            .when(open, |d| {
                d.child(
                    div()
                        .flex()
                        .gap_2()
                        .pt_1()
                        .child(
                            Button::new("incident-call", "Call owner now")
                                .primary()
                                .size(ButtonSize::Sm)
                                .disabled(!s.calls_configured)
                                .render(theme)
                                .on_click(cx.listener(move |v, _, _, cx| {
                                    let id = call_id.clone();
                                    v.run("Calling the owner", cx, move |svc| {
                                        svc.call_now(&id).map(|c| format!("Call {c} requested"))
                                    });
                                })),
                        )
                        .child(
                            Button::new("incident-reinvestigate", "Investigate again")
                                .size(ButtonSize::Sm)
                                .render(theme)
                                .on_click(cx.listener(move |v, _, _, cx| {
                                    let id = redo_id.clone();
                                    v.run("Investigating", cx, move |svc| {
                                        svc.investigate(&id);
                                        Ok("Investigation updated from live Docker data".into())
                                    });
                                })),
                        )
                        .child(
                            Button::new("incident-dismiss", "Dismiss")
                                .ghost()
                                .size(ButtonSize::Sm)
                                .render(theme)
                                .on_click(cx.listener(move |v, _, _, cx| {
                                    let id = dismiss_id.clone();
                                    v.run("Dismissing", cx, move |svc| {
                                        svc.dismiss(&id);
                                        Ok("Incident dismissed".into())
                                    });
                                })),
                        ),
                )
            });

        let mut investigation = panel(theme, "AI investigation");
        match &i.investigation {
            None => {
                investigation = investigation.child(widgets::note(theme, "Investigation running…"))
            }
            Some(inv) => {
                investigation = investigation
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(theme.text))
                            .child(inv.summary.clone()),
                    )
                    .child(
                        div()
                            .pt_1()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.muted))
                            .child("FACTS (FROM DOCKER)"),
                    )
                    .children(
                        inv.facts
                            .iter()
                            .map(|f| bullet(theme, f.clone(), theme.info)),
                    )
                    .child(
                        div()
                            .pt_1()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.muted))
                            .child("HYPOTHESES (NOT CONFIRMED)"),
                    )
                    .children(
                        inv.hypotheses
                            .iter()
                            .map(|h| bullet(theme, h.clone(), theme.warn)),
                    )
                    .children(
                        inv.suggested_action
                            .clone()
                            .map(|a| bullet(theme, format!("Suggested: {a}"), theme.accent)),
                    )
                    .child(widgets::note(
                        theme,
                        format!("investigated in {}", format::millis(inv.duration_ms)),
                    ));
            }
        }

        let logs = panel(theme, "Latest logs").child(match &i.investigation {
            Some(inv) if !inv.log_excerpt.is_empty() => {
                code_block(theme, &inv.log_excerpt).into_any_element()
            }
            _ => widgets::note(theme, "No log lines captured.").into_any_element(),
        });

        let mut approvals = panel(theme, "Approvals");
        let mine: Vec<_> = s
            .approvals
            .iter()
            .filter(|a| a.incident_id.as_ref() == Some(&i.id))
            .collect();
        if mine.is_empty() {
            approvals = approvals.child(widgets::note(theme, "No action requested yet."));
        }
        for a in mine.iter().take(6) {
            let colour = match a.status {
                ApprovalStatus::Pending => theme.warn,
                ApprovalStatus::Approved | ApprovalStatus::Executing | ApprovalStatus::Executed => {
                    theme.ok
                }
                _ => theme.faint,
            };
            approvals = approvals.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child(tag(a.status.label(), colour))
                            .child(div().text_sm().text_color(rgb(theme.text)).child(format!(
                                "{} {} via {}",
                                a.operation,
                                a.target_name,
                                a.channel.label()
                            ))),
                    )
                    .child(widgets::note(
                        theme,
                        format!("{} {}", a.readback, a.confirmation_context),
                    )),
            );
        }
        let restrictions: Vec<_> = s
            .restrictions
            .iter()
            .filter(|r| r.incident_id.is_none() || r.incident_id.as_ref() == Some(&i.id))
            .collect();
        if !restrictions.is_empty() {
            approvals = approvals.child(
                div()
                    .pt_1()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme.muted))
                    .child("RESTRICTIONS (ENFORCED BY KIRI)"),
            );
            for r in restrictions {
                approvals = approvals.child(bullet(
                    theme,
                    format!("{} — set by {}", r.kind.describe(), r.source),
                    theme.danger,
                ));
            }
        }

        let mut metrics = panel(theme, "Measured latencies");
        if i.measurements.is_empty() {
            metrics = metrics.child(widgets::note(
                theme,
                "Durations appear as each step happens.",
            ));
        }
        for m in &i.measurements {
            metrics = metrics.child(row(
                theme,
                format::metric_label(&m.name).to_owned(),
                format::millis(m.millis),
            ));
        }
        if let RecoveryStatus::Verified(v) | RecoveryStatus::Failed(v) = &i.recovery {
            metrics = metrics.child(widgets::note(theme, v.clone()));
        }

        let mut history = panel(theme, "Timeline");
        for e in i.timeline.iter().rev().take(20) {
            history = history.child(
                div()
                    .flex()
                    .gap_2()
                    .text_xs()
                    .child(
                        div()
                            .w(px(70.))
                            .text_color(rgb(theme.faint))
                            .child(format::ago(e.at, s.now)),
                    )
                    .child(
                        div()
                            .w(px(130.))
                            .text_color(rgb(stage_colour(theme, e.stage)))
                            .child(e.stage.label()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_color(rgb(theme.muted))
                            .child(e.note.clone()),
                    ),
            );
        }

        let evidence = panel(theme, "Evidence").children(
            i.evidence
                .iter()
                .rev()
                .take(8)
                .map(|e| bullet(theme, e.clone(), theme.muted)),
        );

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(header)
            .child(
                panel(theme, "Action timeline").child(
                    div()
                        .id("timeline-scroll")
                        .overflow_x_scroll()
                        .child(timeline(theme, i)),
                ),
            )
            .child(
                div()
                    .flex()
                    .gap_4()
                    .items_start()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(investigation)
                            .child(logs)
                            .child(evidence),
                    )
                    .child(
                        div()
                            .w(px(340.))
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(approvals)
                            .child(metrics)
                            .child(history),
                    ),
            )
            .into_any_element()
    }
}
