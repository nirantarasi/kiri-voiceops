//! Engine status card for Overview dashboard.

use gpui::prelude::*;
use gpui::{Context, Div, FontWeight, div, px, rgb};
use kai_application::EngineStatus;

use crate::components::{Badge, Button, ButtonSize, Card};
use crate::theme::Theme;

pub fn render_engine_card<V: 'static>(
    theme: &Theme,
    status: Option<&EngineStatus>,
    starting_engine: bool,
    can_start: bool,
    cx: &mut Context<V>,
    on_start_engine: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
) -> Div {
    let mut card = Card::with_title("Engine Status");

    if starting_engine {
        card = card
            .header_action(Badge::new("Starting…").warn().pill().render(theme))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text))
                            .child("Starting Kiri's engine…"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.muted))
                            .child("The first start sets up the microVM; this takes a few seconds."),
                    ),
            );
        return card.render(theme);
    }

    match status {
        None => {
            card = card
                .header_action(Badge::new("Connecting").accent().pill().render(theme))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(theme.muted))
                        .child("Probing Kiri daemon socket…"),
                );
        }
        Some(EngineStatus::Connected(info)) => {
            card = card
                .header_action(Badge::new("Online").ok().pill().render(theme))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(
                            div()
                                .flex()
                                .items_baseline()
                                .gap_2()
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme.text))
                                        .child("Kiri"),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(theme.accent))
                                        .child(format!("v{}", info.engine_version)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(10.))
                                .text_xs()
                                .text_color(rgb(theme.muted))
                                .child(format!("Docker API {}", info.api_version))
                                .child("·")
                                .child(format!("{}/{}", info.os, info.arch)),
                        ),
                );
        }
        Some(EngineStatus::Unreachable(why)) => {
            let mut content = div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme.danger))
                        .child("Daemon Unreachable"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.muted))
                        .truncate()
                        .child(why.clone()),
                );

            if can_start {
                content = content.child(
                    div().pt_1().child(
                        Button::new("engine-start-btn", "Start Engine")
                            .primary()
                            .size(ButtonSize::Sm)
                            .render(theme)
                            .on_click(cx.listener(move |view, _, _, cx| {
                                on_start_engine(view, cx);
                            })),
                    ),
                );
            }

            card = card
                .header_action(Badge::new("Offline").danger().pill().render(theme))
                .child(content);
        }
    }

    card.render(theme)
}
