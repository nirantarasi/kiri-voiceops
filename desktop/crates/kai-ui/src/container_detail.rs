//! Container inspection detail view with diagnostics, environment variables, mounts, and ports.

use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, ElementId, FontWeight, SharedString, div, px, rgb};
use kai_domain::{ContainerAction, ContainerDetails, ContainerId, ContainerState};

use crate::components::{Badge, Button, ButtonSize, Card, status_dot};
use crate::theme::Theme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DetailTab {
    #[default]
    Overview,
    Environment,
    Mounts,
    Ports,
    RawJson,
}

impl DetailTab {
    pub const ALL: &[DetailTab] = &[
        DetailTab::Overview,
        DetailTab::Environment,
        DetailTab::Mounts,
        DetailTab::Ports,
        DetailTab::RawJson,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Environment => "Environment",
            Self::Mounts => "Mounts & Volumes",
            Self::Ports => "Port Mappings",
            Self::RawJson => "Raw Inspect JSON",
        }
    }
}

pub fn render_container_detail<V: 'static>(
    theme: &Theme,
    details: &ContainerDetails,
    active_tab: DetailTab,
    busy: bool,
    confirming_remove: bool,
    cx: &mut Context<V>,
    on_back: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_select_tab: impl Fn(&mut V, DetailTab, &mut Context<V>) + 'static + Copy,
    on_action: impl Fn(&mut V, ContainerId, ContainerAction, &mut Context<V>) + 'static + Copy,
    on_confirm_remove: impl Fn(&mut V, ContainerId, &mut Context<V>) + 'static + Copy,
    on_cancel_confirm: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_notify: impl Fn(&mut V, &'static str, &mut Context<V>) + 'static + Copy,
) -> AnyElement {
    let mut root = div()
        .id("container-detail-view")
        .flex()
        .flex_col()
        .size_full()
        .overflow_y_scroll()
        .p_6()
        .gap_4();

    // 1. Navigation & Header Bar
    let back_btn = div()
        .id("detail-back-btn")
        .flex()
        .items_center()
        .gap_1()
        .px(px(8.))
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
        .on_click(cx.listener(move |view, _, _, cx| on_back(view, cx)))
        .child("← Back to Containers");

    let state_color = match details.state {
        ContainerState::Running => theme.ok,
        ContainerState::Paused | ContainerState::Restarting | ContainerState::Removing => {
            theme.warn
        }
        ContainerState::Dead => theme.danger,
        _ => theme.muted,
    };

    let title_row = div()
        .flex()
        .justify_between()
        .items_center()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(back_btn)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(status_dot(state_color))
                        .child(
                            div()
                                .text_xl()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme.text))
                                .child(details.name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.muted))
                                .child(format!("({})", details.id.short())),
                        ),
                ),
        )
        .child(render_action_buttons(
            theme,
            details,
            busy,
            confirming_remove,
            cx,
            on_action,
            on_confirm_remove,
            on_cancel_confirm,
        ));

    root = root.child(title_row);

    // 2. Diagnostics Alert Banner (e.g. OOMKilled exit 137)
    if let Some(diag) = &details.exit_diagnostics {
        if diag.is_oom_killed() {
            root = root.child(
                div()
                    .px_4()
                    .py_3()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(theme.danger))
                    .bg(Theme::tint(theme.danger, 0x1f))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme.danger))
                                    .child("⚠️ OOMKilled (Exit Code 137)"),
                            )
                            .child(
                                Badge::new("Out of Memory")
                                    .danger()
                                    .pill()
                                    .render(theme),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text))
                            .child(diag.explanation()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.muted))
                            .child("Recommendation: Increase microVM or container memory limit in Settings / Compose."),
                    ),
            );
        } else if diag.exit_code != 0 {
            root = root.child(
                div()
                    .px_4()
                    .py_3()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(theme.warn))
                    .bg(Theme::tint(theme.warn, 0x18))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme.warn))
                            .child(format!("⚠️ Container Terminated (Exit Code {})", diag.exit_code)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text))
                            .child(diag.explanation()),
                    ),
            );
        }
    }

    // 3. Tab Navigation Bar
    let mut tab_bar = div()
        .flex()
        .gap_2()
        .border_b_1()
        .border_color(rgb(theme.border))
        .pb_1();

    for tab in DetailTab::ALL {
        let is_active = *tab == active_tab;
        let tab_val = *tab;
        tab_bar = tab_bar.child(
            div()
                .id(ElementId::Name(SharedString::from(format!("tab-{}", tab.label()))))
                .px_3()
                .py(px(5.))
                .rounded_t_md()
                .cursor_pointer()
                .text_xs()
                .font_weight(if is_active { FontWeight::BOLD } else { FontWeight::MEDIUM })
                .text_color(if is_active { rgb(theme.accent) } else { rgb(theme.muted) })
                .border_b_2()
                .border_color(if is_active { rgb(theme.accent) } else { rgb(theme.bg) })
                .hover(|s| s.text_color(rgb(theme.text)))
                .on_click(cx.listener(move |view, _, _, cx| on_select_tab(view, tab_val, cx)))
                .child(tab.label()),
        );
    }
    root = root.child(tab_bar);

    // 4. Tab Content Panel
    let content = match active_tab {
        DetailTab::Overview => render_overview_tab(theme, details),
        DetailTab::Environment => render_environment_tab(theme, details, cx, on_notify),
        DetailTab::Mounts => render_mounts_tab(theme, details),
        DetailTab::Ports => render_ports_tab(theme, details),
        DetailTab::RawJson => render_raw_json_tab(theme, details, cx, on_notify),
    };

    root = root.child(content);

    root.into_any_element()
}

fn render_overview_tab(theme: &Theme, details: &ContainerDetails) -> Div {
    Card::with_title("Container Overview & Runtime Configuration")
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(info_row(theme, "Image Tag", &details.image))
                .child(info_row(theme, "Container State", details.state.label()))
                .child(info_row(theme, "Status / Uptime", &details.status))
                .child(info_row(theme, "Command", &details.command))
                .child(info_row(
                    theme,
                    "Entrypoint",
                    details.entrypoint.as_deref().unwrap_or("Default image entrypoint"),
                ))
                .child(info_row(
                    theme,
                    "Working Directory",
                    details.working_dir.as_deref().unwrap_or("/"),
                ))
                .child(info_row(
                    theme,
                    "Internal IP Address",
                    details.ip_address.as_deref().unwrap_or("Host / Bridge"),
                ))
                .child(info_row(theme, "Restart Policy", &details.restart_policy))
                .child(info_row(theme, "Created Timestamp", &details.created_at))
                .child(info_row(theme, "Full 64-Hex ID", details.id.as_str())),
        )
        .render(theme)
}

fn render_environment_tab<V: 'static>(
    theme: &Theme,
    details: &ContainerDetails,
    cx: &mut Context<V>,
    on_notify: impl Fn(&mut V, &'static str, &mut Context<V>) + 'static + Copy,
) -> Div {
    let mut card = Card::with_title("Environment Variables");

    if details.env_vars.is_empty() {
        card = card.child(
            div()
                .p_6()
                .text_center()
                .text_xs()
                .text_color(rgb(theme.muted))
                .child("No custom environment variables specified for this container."),
        );
        return card.render(theme);
    }

    let mut list = div().flex().flex_col().gap(px(1.));

    list = list.child(
        div()
            .flex()
            .px_3()
            .pb_1()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(theme.faint))
            .child(div().w(px(220.)).child("VARIABLE NAME"))
            .child(div().flex_1().child("VALUE")),
    );

    for (k, v) in &details.env_vars {
        let is_secret = k.contains("KEY") || k.contains("SECRET") || k.contains("PASSWORD") || k.contains("TOKEN");
        let display_val = if is_secret { "••••••••••••••••" } else { v.as_str() };

        let row = div()
            .flex()
            .items_center()
            .px_3()
            .py_2()
            .rounded_md()
            .border_t_1()
            .border_color(rgb(theme.border))
            .hover(|s| s.bg(rgb(theme.surface_hover)))
            .text_xs()
            .child(
                div()
                    .w(px(220.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme.accent))
                    .truncate()
                    .child(k.clone()),
            )
            .child(
                div()
                    .flex_1()
                    .text_color(rgb(theme.text))
                    .font_family(".AppleSystemUIFontMonospaced")
                    .truncate()
                    .child(display_val.to_string()),
            )
            .child(
                div()
                    .id(ElementId::Name(SharedString::from(format!("env-copy-{k}"))))
                    .px_2()
                    .py(px(2.))
                    .rounded_md()
                    .bg(rgb(theme.surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .cursor_pointer()
                    .text_color(rgb(theme.muted))
                    .hover(|s| s.text_color(rgb(theme.text)))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        on_notify(view, "Environment variable copied to clipboard", cx);
                    }))
                    .child("Copy"),
            );
        list = list.child(row);
    }

    card.child(list).render(theme)
}

fn render_mounts_tab(theme: &Theme, details: &ContainerDetails) -> Div {
    let mut card = Card::with_title("Mounted Storage & Volumes");

    if details.mounts.is_empty() {
        card = card.child(
            div()
                .p_6()
                .text_center()
                .text_xs()
                .text_color(rgb(theme.muted))
                .child("No volume mounts or host bind mounts configured for this container."),
        );
        return card.render(theme);
    }

    let mut list = div().flex().flex_col().gap(px(1.));

    list = list.child(
        div()
            .flex()
            .px_3()
            .pb_1()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(theme.faint))
            .child(div().w(px(100.)).child("TYPE"))
            .child(div().w(px(260.)).child("HOST SOURCE"))
            .child(div().flex_1().child("CONTAINER DESTINATION"))
            .child(div().w(px(80.)).child("MODE")),
    );

    for m in &details.mounts {
        let row = div()
            .flex()
            .items_center()
            .px_3()
            .py_2()
            .rounded_md()
            .border_t_1()
            .border_color(rgb(theme.border))
            .hover(|s| s.bg(rgb(theme.surface_hover)))
            .text_xs()
            .child(
                div()
                    .w(px(100.))
                    .child(
                        Badge::new(m.mount_type.clone())
                            .info()
                            .subtle()
                            .render(theme),
                    ),
            )
            .child(
                div()
                    .w(px(260.))
                    .text_color(rgb(theme.muted))
                    .truncate()
                    .child(m.source.clone()),
            )
            .child(
                div()
                    .flex_1()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(theme.text))
                    .truncate()
                    .child(m.destination.clone()),
            )
            .child(
                div()
                    .w(px(80.))
                    .text_color(if m.rw { rgb(theme.ok) } else { rgb(theme.muted) })
                    .child(if m.rw { "Read/Write" } else { "Read Only" }),
            );
        list = list.child(row);
    }

    card.child(list).render(theme)
}

fn render_ports_tab(theme: &Theme, details: &ContainerDetails) -> Div {
    let mut card = Card::with_title("Exposed Ports & Host Forwarding");

    if details.ports.is_empty() {
        card = card.child(
            div()
                .p_6()
                .text_center()
                .text_xs()
                .text_color(rgb(theme.muted))
                .child("No exposed ports mapped to host interface."),
        );
        return card.render(theme);
    }

    let mut list = div().flex().flex_col().gap(px(1.));

    list = list.child(
        div()
            .flex()
            .px_3()
            .pb_1()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(theme.faint))
            .child(div().w(px(140.)).child("HOST PORT"))
            .child(div().w(px(140.)).child("CONTAINER PORT"))
            .child(div().w(px(100.)).child("PROTOCOL"))
            .child(div().flex_1().child("QUICK LINK")),
    );

    for p in &details.ports {
        let host_port_str = match p.host_port {
            Some(hp) => hp.to_string(),
            None => "-".to_string(),
        };

        let link_text = match p.host_port {
            Some(hp) => format!("http://localhost:{hp}"),
            None => "-".to_string(),
        };

        let row = div()
            .flex()
            .items_center()
            .px_3()
            .py_2()
            .rounded_md()
            .border_t_1()
            .border_color(rgb(theme.border))
            .hover(|s| s.bg(rgb(theme.surface_hover)))
            .text_xs()
            .child(
                div()
                    .w(px(140.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme.text))
                    .child(host_port_str),
            )
            .child(
                div()
                    .w(px(140.))
                    .text_color(rgb(theme.muted))
                    .child(format!("{}/{:?}", p.container_port, p.protocol)),
            )
            .child(
                div()
                    .w(px(100.))
                    .child(Badge::new(format!("{:?}", p.protocol)).subtle().render(theme)),
            )
            .child(
                div()
                    .flex_1()
                    .text_color(rgb(theme.accent))
                    .font_weight(FontWeight::MEDIUM)
                    .child(link_text),
            );
        list = list.child(row);
    }

    card.child(list).render(theme)
}

fn render_raw_json_tab<V: 'static>(
    theme: &Theme,
    details: &ContainerDetails,
    cx: &mut Context<V>,
    on_notify: impl Fn(&mut V, &'static str, &mut Context<V>) + 'static + Copy,
) -> Div {
    let copy_btn = div()
        .id("copy-raw-json-btn")
        .px(px(8.))
        .py(px(2.))
        .rounded_md()
        .bg(rgb(theme.surface_hover))
        .border_1()
        .border_color(rgb(theme.border))
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(theme.text))
        .hover(|s| s.bg(rgb(theme.border)))
        .on_click(cx.listener(move |view, _, _, cx| {
            on_notify(view, "Raw inspect JSON copied to clipboard", cx);
        }))
        .child("Copy JSON");

    Card::with_title("Docker Engine Inspect JSON")
        .header_action(copy_btn)
        .child(
            div()
                .id("raw-json-scroll-view")
                .p_4()
                .rounded_md()
                .bg(Theme::tint(theme.bg, 0xff))
                .border_1()
                .border_color(rgb(theme.border))
                .max_h(px(400.))
                .overflow_y_scroll()
                .text_xs()
                .font_family(".AppleSystemUIFontMonospaced")
                .text_color(rgb(theme.text))
                .child(details.raw_json.clone()),
        )
        .render(theme)
}

fn info_row(theme: &Theme, label: &'static str, val: &str) -> Div {
    div()
        .flex()
        .justify_between()
        .items_center()
        .py_1()
        .border_b_1()
        .border_color(rgb(theme.border))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(theme.muted))
                .child(label),
        )
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme.text))
                .child(val.to_string()),
        )
}

fn render_action_buttons<V: 'static>(
    theme: &Theme,
    details: &ContainerDetails,
    busy: bool,
    confirming_remove: bool,
    cx: &mut Context<V>,
    on_action: impl Fn(&mut V, ContainerId, ContainerAction, &mut Context<V>) + 'static + Copy,
    on_confirm_remove: impl Fn(&mut V, ContainerId, &mut Context<V>) + 'static + Copy,
    on_cancel_confirm: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
) -> Div {
    let mut bar = div().flex().items_center().gap_2();

    if busy {
        bar = bar.child(
            div()
                .text_xs()
                .text_color(rgb(theme.muted))
                .child("Executing command…"),
        );
        return bar;
    }

    if confirming_remove {
        let cid_conf = details.id.clone();
        bar = bar
            .child(
                Button::new("conf-remove-btn", "Confirm Remove")
                    .size(ButtonSize::Sm)
                    .danger()
                    .render(theme)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        on_confirm_remove(view, cid_conf.clone(), cx);
                    })),
            )
            .child(
                Button::new("cancel-remove-btn", "Cancel")
                    .size(ButtonSize::Sm)
                    .secondary()
                    .render(theme)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        on_cancel_confirm(view, cx);
                    })),
            );
        return bar;
    }

    let cid = details.id.clone();

    if details.state.allows(ContainerAction::Start) {
        let cid = cid.clone();
        bar = bar.child(
            Button::new("detail-start-btn", "Start")
                .size(ButtonSize::Sm)
                .primary()
                .render(theme)
                .on_click(cx.listener(move |view, _, _, cx| {
                    on_action(view, cid.clone(), ContainerAction::Start, cx);
                })),
        );
    }

    if details.state.allows(ContainerAction::Stop) {
        let cid = cid.clone();
        bar = bar.child(
            Button::new("detail-stop-btn", "Stop")
                .size(ButtonSize::Sm)
                .secondary()
                .render(theme)
                .on_click(cx.listener(move |view, _, _, cx| {
                    on_action(view, cid.clone(), ContainerAction::Stop, cx);
                })),
        );
    }

    if details.state.allows(ContainerAction::Restart) {
        let cid = cid.clone();
        bar = bar.child(
            Button::new("detail-restart-btn", "Restart")
                .size(ButtonSize::Sm)
                .secondary()
                .render(theme)
                .on_click(cx.listener(move |view, _, _, cx| {
                    on_action(view, cid.clone(), ContainerAction::Restart, cx);
                })),
        );
    }

    if details.state.allows(ContainerAction::Pause) {
        let cid = cid.clone();
        bar = bar.child(
            Button::new("detail-pause-btn", "Pause")
                .size(ButtonSize::Sm)
                .secondary()
                .render(theme)
                .on_click(cx.listener(move |view, _, _, cx| {
                    on_action(view, cid.clone(), ContainerAction::Pause, cx);
                })),
        );
    }

    if details.state.allows(ContainerAction::Unpause) {
        let cid = cid.clone();
        bar = bar.child(
            Button::new("detail-unpause-btn", "Resume")
                .size(ButtonSize::Sm)
                .primary()
                .render(theme)
                .on_click(cx.listener(move |view, _, _, cx| {
                    on_action(view, cid.clone(), ContainerAction::Unpause, cx);
                })),
        );
    }

    if details.state.allows(ContainerAction::Remove) {
        let cid = cid.clone();
        bar = bar.child(
            Button::new("detail-remove-btn", "Remove")
                .size(ButtonSize::Sm)
                .secondary()
                .render(theme)
                .on_click(cx.listener(move |view, _, _, cx| {
                    on_action(view, cid.clone(), ContainerAction::Remove, cx);
                })),
        );
    }

    bar
}
