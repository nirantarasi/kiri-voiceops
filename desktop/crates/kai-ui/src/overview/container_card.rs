//! Container summary card with visual distribution meter for Overview dashboard.

use gpui::prelude::*;
use gpui::{Context, Div, FontWeight, div, px, rgb};
use kai_domain::ContainerStatsSummary;
use rune_motion::tokens as motion;

use crate::components::Card;
use crate::model::Section;
use crate::theme::Theme;

pub fn render_container_card<V: 'static>(
    theme: &Theme,
    stats: &ContainerStatsSummary,
    cx: &mut Context<V>,
    on_show_containers: impl Fn(&mut V, Section, &mut Context<V>) + 'static + Copy,
) -> Div {
    let _spring = motion::SNAP;
    let running_pct = if stats.total > 0 {
        (stats.running as f32 / stats.total as f32) * 100.0
    } else {
        0.0
    };
    let paused_pct = if stats.total > 0 {
        (stats.paused as f32 / stats.total as f32) * 100.0
    } else {
        0.0
    };
    let stopped_pct = if stats.total > 0 {
        (stats.stopped as f32 / stats.total as f32) * 100.0
    } else {
        0.0
    };

    let view_all_btn = div()
        .id("view-all-containers-btn")
        .px(px(6.))
        .py(px(2.))
        .rounded_md()
        .cursor_pointer()
        .bg(rgb(theme.surface_hover))
        .hover(|s| s.bg(rgb(theme.border)))
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(theme.accent))
        .on_click(cx.listener(move |view, _, _, cx| {
            on_show_containers(view, Section::Containers, cx);
        }))
        .child("View All ⌘2");

    Card::with_title("Containers")
        .header_action(view_all_btn)
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap_2()
                        .child(
                            div()
                                .text_2xl()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme.text))
                                .child(format!("{}", stats.total)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.muted))
                                .child("total containers"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .text_xs()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .child(div().size(px(6.)).rounded_full().bg(rgb(theme.ok)))
                                .child(
                                    div()
                                        .text_color(rgb(theme.ok))
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(format!("{} running", stats.running)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .child(div().size(px(6.)).rounded_full().bg(rgb(theme.muted)))
                                .child(
                                    div()
                                        .text_color(rgb(theme.muted))
                                        .child(format!("{} stopped", stats.stopped)),
                                ),
                        ),
                ),
        )
        // Visual distribution bar
        .child(
            div()
                .mt_2()
                .w_full()
                .h(px(6.))
                .rounded_full()
                .bg(rgb(theme.border))
                .flex()
                .overflow_hidden()
                .when(running_pct > 0.0, |d| {
                    d.child(
                        div()
                            .h_full()
                            .flex_grow(running_pct)
                            .bg(rgb(theme.ok)),
                    )
                })
                .when(paused_pct > 0.0, |d| {
                    d.child(
                        div()
                            .h_full()
                            .flex_grow(paused_pct)
                            .bg(rgb(theme.warn)),
                    )
                })
                .when(stopped_pct > 0.0, |d| {
                    d.child(
                        div()
                            .h_full()
                            .flex_grow(stopped_pct)
                            .bg(Theme::tint(theme.muted, 0x88)),
                    )
                })
                .when(stats.total == 0, |d| {
                    d.child(div().size_full().bg(Theme::tint(theme.muted, 0x44)))
                }),
        )
        .render(theme)
}
