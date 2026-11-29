//! Settings and Preferences view for Kai Desktop.

use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, FontWeight, Stateful, div, px, rgb};

use crate::components::Card;
use crate::theme::{Theme, ThemePreference};

pub fn render_settings_view<V: 'static>(
    theme: &Theme,
    current_pref: ThemePreference,
    engine_socket: &str,
    can_start_engine: bool,
    cx: &mut Context<V>,
    on_set_theme: impl Fn(&mut V, ThemePreference, &mut Context<V>) + 'static + Copy,
) -> AnyElement {
    let mut root = div()
        .id("settings-view")
        .flex()
        .flex_col()
        .gap_4()
        .p_6()
        .overflow_y_scroll()
        .flex_1();

    // 1. Appearance / Theme Card
    let theme_card = Card::with_title("Appearance & Theme")
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.muted))
                        .child("Select your preferred visual appearance. Changes apply instantly."),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .pt_1()
                        .child(theme_option_button(
                            theme,
                            "theme-system",
                            "System Auto",
                            "Follows macOS dark/light setting",
                            current_pref == ThemePreference::System,
                            cx,
                            move |view, cx| on_set_theme(view, ThemePreference::System, cx),
                        ))
                        .child(theme_option_button(
                            theme,
                            "theme-dark",
                            "Dark Mode",
                            "Deep charcoal navy with purple accent",
                            current_pref == ThemePreference::Dark,
                            cx,
                            move |view, cx| on_set_theme(view, ThemePreference::Dark, cx),
                        ))
                        .child(theme_option_button(
                            theme,
                            "theme-light",
                            "Light Mode",
                            "Crisp white with purple accent",
                            current_pref == ThemePreference::Light,
                            cx,
                            move |view, cx| on_set_theme(view, ThemePreference::Light, cx),
                        )),
                ),
        )
        .render(theme);

    // 2. Engine & Runtime Card
    let engine_card = Card::with_title("Container Engine & Runtime")
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(setting_row(
                    theme,
                    "Active Daemon Socket",
                    engine_socket,
                    "Default local Unix domain socket for Docker Engine API",
                ))
                .child(setting_row(
                    theme,
                    "Embedded Engine Supervisor",
                    if can_start_engine { "Enabled (Automatic launch)" } else { "External Daemon" },
                    "Kai automatically manages the lifecycle of the bundled Kiri microVM",
                ))
                .child(setting_row(
                    theme,
                    "Socket Protocol",
                    "Docker Engine API v1.45 (HTTP/1.1 over Unix Socket)",
                    "Standard compatible REST protocol without third-party CLI wrappers",
                )),
        )
        .render(theme);

    // 3. Keyboard Shortcuts Cheat Sheet
    let shortcuts_card = Card::with_title("Keyboard Shortcuts Cheat Sheet")
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(shortcut_row(theme, "⌘ ,", "Open Preferences & Settings"))
                .child(shortcut_row(theme, "⌘ 1", "Overview Dashboard"))
                .child(shortcut_row(theme, "⌘ 2", "Containers Workspace"))
                .child(shortcut_row(theme, "⌘ K", "Global Command Palette & Search"))
                .child(shortcut_row(theme, "⌘ R", "Force Refresh Engine & Containers"))
                .child(shortcut_row(theme, "⌘ ⇧ A", "Toggle Show/Hide Stopped Containers"))
                .child(shortcut_row(theme, "↑ / ↓", "Navigate results in Command Palette"))
                .child(shortcut_row(theme, "Enter", "Execute highlighted action"))
                .child(shortcut_row(theme, "Escape", "Dismiss Modal / Command Palette / Banner")),
        )
        .render(theme);

    // 4. System Diagnostics & Logs
    let diag_card = Card::with_title("System Diagnostics & File Locations")
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(setting_row(
                    theme,
                    "Application Log",
                    "~/Library/Logs/Kai/kai.log",
                    "Desktop interface and GPUI event log",
                ))
                .child(setting_row(
                    theme,
                    "Engine Daemon Log",
                    "~/.kiri/daemon.log",
                    "Kiri microVM runtime, network, and storage log",
                ))
                .child(setting_row(
                    theme,
                    "Persistent Storage Root",
                    "~/.kiri/",
                    "Guest kernel disk, images, and container data",
                )),
        )
        .render(theme);

    root = root
        .child(theme_card)
        .child(engine_card)
        .child(shortcuts_card)
        .child(diag_card);

    root.into_any_element()
}

fn theme_option_button<V: 'static>(
    theme: &Theme,
    id: &'static str,
    title: &'static str,
    desc: &'static str,
    is_active: bool,
    cx: &mut Context<V>,
    on_click: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
) -> Stateful<Div> {
    let border_color = if is_active {
        theme.accent
    } else {
        theme.border
    };
    let bg_color = if is_active {
        Theme::tint(theme.accent, 0x18)
    } else {
        Theme::color(theme.surface)
    };

    div()
        .id(id)
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(3.))
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(rgb(border_color))
        .bg(bg_color)
        .hover(|s| s.bg(rgb(theme.surface_hover)))
        .cursor_pointer()
        .on_click(cx.listener(move |view, _, _, cx| on_click(view, cx)))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if is_active { rgb(theme.accent) } else { rgb(theme.text) })
                        .child(title),
                )
                .when(is_active, |d| {
                    d.child(
                        div()
                            .px(px(6.))
                            .py(px(1.))
                            .rounded_full()
                            .bg(rgb(theme.accent))
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme.accent_text))
                            .child("Active"),
                    )
                }),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(theme.muted))
                .child(desc),
        )
}

fn setting_row(theme: &Theme, label: &'static str, value: &str, description: &'static str) -> Div {
    div()
        .flex()
        .justify_between()
        .items_center()
        .py_1()
        .border_b_1()
        .border_color(rgb(theme.border))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme.text))
                        .child(label),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.faint))
                        .child(description),
                ),
        )
        .child(
            div()
                .px(px(8.))
                .py(px(2.))
                .rounded_md()
                .bg(rgb(theme.surface_hover))
                .border_1()
                .border_color(rgb(theme.border))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(theme.text))
                .child(value.to_string()),
        )
}

fn shortcut_row(theme: &Theme, shortcut: &'static str, description: &'static str) -> Div {
    div()
        .flex()
        .justify_between()
        .items_center()
        .py(px(3.))
        .px_2()
        .rounded_md()
        .hover(|s| s.bg(rgb(theme.surface_hover)))
        .text_xs()
        .child(
            div()
                .text_color(rgb(theme.text))
                .child(description),
        )
        .child(
            div()
                .px(px(6.))
                .py(px(2.))
                .rounded_sm()
                .bg(Theme::tint(theme.accent, 0x18))
                .text_color(rgb(theme.accent))
                .font_weight(FontWeight::SEMIBOLD)
                .child(shortcut),
        )
}
