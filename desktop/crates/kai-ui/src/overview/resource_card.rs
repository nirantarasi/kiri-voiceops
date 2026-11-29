//! Resource usage card for Overview dashboard.

use gpui::prelude::*;
use gpui::{Div, FontWeight, div, px, rgb};
use kai_domain::ResourceMetrics;

use crate::components::Card;
use crate::theme::Theme;

pub fn render_resource_card(theme: &Theme, metrics: &ResourceMetrics) -> Div {
    let mut card = Card::with_title("Resource Usage");

    if metrics.status.is_available() {
        let cpu_val = metrics.cpu_percent.unwrap_or(0.0);
        let mem_val = metrics.memory_used_bytes.unwrap_or(0);
        let mem_total = metrics.memory_total_bytes.unwrap_or(1);
        let mem_pct = ((mem_val as f64 / mem_total as f64) * 100.0) as u32;

        card = card.child(
            div()
                .flex()
                .justify_between()
                .gap_4()
                .child(stat_dial(theme, "CPU", format!("{:.1}%", cpu_val), cpu_val as u32))
                .child(stat_dial(theme, "Memory", format!("{}%", mem_pct), mem_pct))
                .child(stat_dial(theme, "Disk", "Normal".to_string(), 45)),
        );
    } else {
        // Honest unavailable state: no fabricated production percentages!
        card = card.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .py_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().size(px(6.)).rounded_full().bg(rgb(theme.faint)))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme.muted))
                                .child("Host Telemetry Inactive"),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.faint))
                        .child("Daemon resource /stats metrics activate in Phase 11 (Observability Platform)."),
                ),
        );
    }

    card.render(theme)
}

fn stat_dial(theme: &Theme, label: &'static str, val_str: String, pct: u32) -> Div {
    let bar_color = if pct > 80 {
        theme.danger
    } else if pct > 60 {
        theme.warn
    } else {
        theme.info
    };

    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(
            div()
                .flex()
                .justify_between()
                .text_xs()
                .child(div().text_color(rgb(theme.muted)).child(label))
                .child(div().font_weight(FontWeight::SEMIBOLD).text_color(rgb(theme.text)).child(val_str)),
        )
        .child(
            div()
                .w_full()
                .h(px(4.))
                .rounded_full()
                .bg(rgb(theme.border))
                .flex()
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .flex_grow(pct.min(100) as f32)
                        .rounded_full()
                        .bg(rgb(bar_color)),
                )
                .when(pct < 100, |d| {
                    d.child(
                        div()
                            .h_full()
                            .flex_grow((100 - pct.min(100)) as f32),
                    )
                }),
        )
}
