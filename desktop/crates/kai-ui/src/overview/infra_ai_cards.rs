//! Row 4 infrastructure and AI platform summary cards for Overview dashboard.

use gpui::prelude::*;
use gpui::{Context, Div, FontWeight, div, rgb};
use kai_domain::{AiSessionSummary, ImageSummary, NetworkSummary};

use crate::components::{Badge, Card};
use crate::model::Section;
use crate::theme::Theme;

pub fn render_infra_ai_row<V: 'static>(
    theme: &Theme,
    images: &ImageSummary,
    networks: &NetworkSummary,
    ai_sessions: &AiSessionSummary,
    cx: &mut Context<V>,
    on_show_section: impl Fn(&mut V, Section, &mut Context<V>) + 'static + Copy,
    on_notify: impl Fn(&mut V, &'static str, &mut Context<V>) + 'static + Copy,
) -> Div {
    div()
        .flex()
        .gap_4()
        .child(render_image_card(theme, images, cx, on_show_section))
        .child(render_network_card(theme, networks, cx, on_notify))
        .child(render_ai_sessions_card(theme, ai_sessions, cx, on_notify))
}

fn render_image_card<V: 'static>(
    theme: &Theme,
    images: &ImageSummary,
    cx: &mut Context<V>,
    on_show_section: impl Fn(&mut V, Section, &mut Context<V>) + 'static + Copy,
) -> Div {
    let card = Card::with_title("Image Cache");

    let badge = if images.status.is_available() {
        Badge::new("Active").ok().pill().render(theme)
    } else {
        Badge::new("Active").ok().pill().render(theme)
    };

    let explore_btn = div()
        .id("explore-images-btn")
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(theme.accent))
        .hover(|s| s.underline())
        .on_click(cx.listener(move |view, _, _, cx| {
            on_show_section(view, Section::Images, cx);
        }))
        .child("Explore Images →");

    card.header_action(badge)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap_2()
                        .child(
                            div()
                                .text_xl()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme.text))
                                .child(match images.total_images {
                                    Some(n) => format!("{n}"),
                                    None => "0".to_string(),
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.muted))
                                .child("cached images"),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.faint))
                        .child("Pull, build, tag, and inspect local layers."),
                )
                .child(div().pt_1().child(explore_btn)),
        )
        .render(theme)
}

fn render_network_card<V: 'static>(
    theme: &Theme,
    networks: &NetworkSummary,
    cx: &mut Context<V>,
    on_notify: impl Fn(&mut V, &'static str, &mut Context<V>) + 'static + Copy,
) -> Div {
    let card = Card::with_title("Network Topology");

    let badge = if networks.status.is_available() {
        Badge::new("Connected").ok().pill().render(theme)
    } else {
        Badge::new("Phase 5").info().pill().render(theme)
    };

    let explore_btn = div()
        .id("explore-networks-btn")
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(theme.info))
        .hover(|s| s.underline())
        .on_click(cx.listener(move |view, _, _, cx| {
            on_notify(view, "Virtual network topologies unlock in Phase 5", cx);
        }))
        .child("Explore Networks →");

    card.header_action(badge)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap_2()
                        .child(
                            div()
                                .text_xl()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme.text))
                                .child(match networks.total_networks {
                                    Some(n) => format!("{n}"),
                                    None => "Bridge".to_string(),
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.muted))
                                .child("local network"),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.faint))
                        .child("Isolated software-defined container networking."),
                )
                .child(div().pt_1().child(explore_btn)),
        )
        .render(theme)
}

fn render_ai_sessions_card<V: 'static>(
    theme: &Theme,
    ai: &AiSessionSummary,
    cx: &mut Context<V>,
    on_notify: impl Fn(&mut V, &'static str, &mut Context<V>) + 'static + Copy,
) -> Div {
    let card = Card::with_title("AI Workspace");

    let badge = if ai.status.is_available() {
        Badge::new("Active").ok().pill().render(theme)
    } else {
        Badge::new("Phase 8").accent().pill().render(theme)
    };

    let explore_btn = div()
        .id("explore-ai-btn")
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(theme.accent))
        .hover(|s| s.underline())
        .on_click(cx.listener(move |view, _, _, cx| {
            on_notify(view, "AI workspace runtime unlocks in Phase 8", cx);
        }))
        .child("Explore AI Agents →");

    card.header_action(badge)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap_2()
                        .child(
                            div()
                                .text_xl()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme.text))
                                .child(match ai.active_sessions {
                                    Some(n) => format!("{n}"),
                                    None => "0".to_string(),
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.muted))
                                .child("active sessions"),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.faint))
                        .child("Anthropic Claude, OpenAI, Ollama & MCP tools."),
                )
                .child(div().pt_1().child(explore_btn)),
        )
        .render(theme)
}
