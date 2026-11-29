//! Horizontal Quick Actions bar for Overview dashboard.

use gpui::prelude::*;
use gpui::{Context, Div, FontWeight, div, px, rgb};

use crate::model::Section;
use crate::theme::Theme;

pub fn render_quick_actions<V: 'static>(
    theme: &Theme,
    can_start_engine: bool,
    show_stopped: bool,
    cx: &mut Context<V>,
    on_refresh: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_start_engine: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_toggle_stopped: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_toggle_palette: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_show_containers: impl Fn(&mut V, Section, &mut Context<V>) + 'static + Copy,
) -> Div {
    let mut bar = div()
        .flex()
        .items_center()
        .gap_2()
        .px_4()
        .py_3()
        .rounded_lg()
        .border_1()
        .border_color(rgb(theme.border))
        .bg(rgb(theme.surface));

    // Title label
    bar = bar.child(
        div()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(theme.muted))
            .pr_2()
            .child("QUICK ACTIONS:"),
    );

    // 1. Refresh action
    bar = bar.child(action_button(
        theme,
        "qa-refresh",
        "↻ Refresh",
        "⌘R",
        cx,
        move |view, cx| on_refresh(view, cx),
    ));

    // 2. Start Engine action (if applicable)
    if can_start_engine {
        bar = bar.child(action_button(
            theme,
            "qa-start-engine",
            "▶ Start Engine",
            "",
            cx,
            move |view, cx| on_start_engine(view, cx),
        ));
    }

    // 3. Toggle Stopped action
    let stopped_label = if show_stopped {
        "Hide Stopped"
    } else {
        "Show Stopped"
    };
    bar = bar.child(action_button(
        theme,
        "qa-toggle-stopped",
        stopped_label,
        "⌘⇧A",
        cx,
        move |view, cx| on_toggle_stopped(view, cx),
    ));

    // 4. Command Palette
    bar = bar.child(action_button(
        theme,
        "qa-palette",
        "Command Palette",
        "⌘K",
        cx,
        move |view, cx| on_toggle_palette(view, cx),
    ));

    // 5. Containers view
    bar = bar.child(action_button(
        theme,
        "qa-containers",
        "Containers View",
        "⌘2",
        cx,
        move |view, cx| on_show_containers(view, Section::Containers, cx),
    ));

    // 6. Images view (Phase 4)
    bar = bar.child(action_button(
        theme,
        "qa-images",
        "Images View",
        "⌘4",
        cx,
        move |view, cx| on_show_containers(view, Section::Images, cx),
    ));

    bar
}

fn action_button<V: 'static>(
    theme: &Theme,
    id: &'static str,
    label: &'static str,
    shortcut: &'static str,
    cx: &mut Context<V>,
    on_click: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
) -> gpui::Stateful<Div> {
    let mut btn = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(10.))
        .py(px(4.))
        .rounded_md()
        .border_1()
        .border_color(rgb(theme.border))
        .bg(rgb(theme.surface_hover))
        .hover(|s| s.bg(rgb(theme.border)))
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(theme.text))
        .on_click(cx.listener(move |view, _, _, cx| on_click(view, cx)))
        .child(label);

    if !shortcut.is_empty() {
        btn = btn.child(
            div()
                .px(px(4.))
                .py(px(1.))
                .rounded_sm()
                .bg(Theme::tint(theme.accent, 0x18))
                .text_color(rgb(theme.accent))
                .text_size(px(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(shortcut),
        );
    }

    btn
}
