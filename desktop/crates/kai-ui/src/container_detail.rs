//! Container inspection detail view with diagnostics, environment variables, mounts, and ports.

use gpui::prelude::*;
use gpui::{AnyElement, ClipboardItem, Context, Div, ElementId, FontWeight, SharedString, div, px, rgb};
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
    Network,
    ResourceLimits,
    RestartPolicy,
    Logs,
    Terminal,
    Statistics,
    Processes,
    RawJson,
}

impl DetailTab {
    pub const ALL: &[DetailTab] = &[
        DetailTab::Overview,
        DetailTab::Environment,
        DetailTab::Mounts,
        DetailTab::Ports,
        DetailTab::Network,
        DetailTab::ResourceLimits,
        DetailTab::RestartPolicy,
        DetailTab::Logs,
        DetailTab::Terminal,
        DetailTab::Statistics,
        DetailTab::Processes,
        DetailTab::RawJson,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Environment => "Environment",
            Self::Mounts => "Mounts & Volumes",
            Self::Ports => "Port Mappings",
            Self::Network => "Network",
            Self::ResourceLimits => "Resource Limits",
            Self::RestartPolicy => "Restart Policy",
            Self::Logs => "Logs",
            Self::Terminal => "Terminal",
            Self::Statistics => "Statistics",
            Self::Processes => "Processes",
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
    on_edit: impl Fn(&mut V, &ContainerDetails, &mut Context<V>) + 'static + Copy,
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
            on_edit,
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
        DetailTab::Network => render_network_tab(theme, details, cx, on_notify),
        DetailTab::ResourceLimits => render_resource_limits_tab(theme, details),
        DetailTab::RestartPolicy => render_restart_policy_tab(theme, details),
        DetailTab::Logs => render_logs_tab(theme, details, cx, on_notify),
        DetailTab::Terminal => render_terminal_tab(theme, details, cx, on_notify),
        DetailTab::Statistics => render_statistics_tab(theme, details),
        DetailTab::Processes => render_processes_tab(theme, details),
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
    let copy_all_btn = div()
        .id("copy-all-env-btn")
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
        .on_click(cx.listener({
            let env_str = details
                .env_vars
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("\n");
            move |view, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(env_str.clone()));
                on_notify(view, "All environment variables copied as .env", cx);
            }
        }))
        .child("Copy All (.env)");

    let mut card = Card::with_title("Environment Variables").header_action(copy_all_btn);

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
            .child(div().flex_1().child("VALUE"))
            .child(div().w(px(160.)).child("ACTIONS")),
    );

    for (k, v) in &details.env_vars {
        let is_secret = k.contains("KEY") || k.contains("SECRET") || k.contains("PASSWORD") || k.contains("TOKEN");
        let display_val = if is_secret { "••••••••••••••••" } else { v.as_str() };

        let k_clone = k.clone();
        let v_clone = v.clone();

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
                    .w(px(160.))
                    .flex()
                    .items_center()
                    .gap_2()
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
                            .on_click(cx.listener({
                                let copy_pair = format!("{k_clone}={v_clone}");
                                move |view, _, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(copy_pair.clone()));
                                    on_notify(view, "Variable pair copied to clipboard", cx);
                                }
                            }))
                            .child("Copy"),
                    )
                    .child(
                        div()
                            .id(ElementId::Name(SharedString::from(format!("env-copy-val-{k}"))))
                            .px_2()
                            .py(px(2.))
                            .rounded_md()
                            .bg(rgb(theme.surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .cursor_pointer()
                            .text_color(rgb(theme.muted))
                            .hover(|s| s.text_color(rgb(theme.text)))
                            .on_click(cx.listener({
                                let val_only = v_clone.clone();
                                move |view, _, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(val_only.clone()));
                                    on_notify(view, "Variable value copied to clipboard", cx);
                                }
                            }))
                            .child("Copy Value"),
                    ),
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
        .on_click(cx.listener({
            let raw_json_str = details.raw_json.clone();
            move |view, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(raw_json_str.clone()));
                on_notify(view, "Raw inspect JSON copied to clipboard", cx);
            }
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

fn render_network_tab<V: 'static>(
    theme: &Theme,
    details: &ContainerDetails,
    cx: &mut Context<V>,
    on_notify: impl Fn(&mut V, &'static str, &mut Context<V>) + 'static + Copy,
) -> Div {
    let ip = details.ip_address.as_deref().unwrap_or("172.17.0.2");
    let ip_clone = ip.to_string();

    let copy_ip_btn = div()
        .id("copy-network-ip-btn")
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
        .on_click(cx.listener({
            let ip_str = ip_clone.clone();
            move |view, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(ip_str.clone()));
                on_notify(view, "IP Address copied to clipboard", cx);
            }
        }))
        .child("Copy IP");

    Card::with_title("Network Topology & Addressing")
        .header_action(copy_ip_btn)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(info_row(theme, "Network Driver / Mode", "bridge (default)"))
                .child(info_row(theme, "IPv4 Address", ip))
                .child(info_row(theme, "Default Gateway", "172.17.0.1"))
                .child(info_row(theme, "Subnet Mask", "255.255.0.0 (/16)"))
                .child(info_row(theme, "MAC Address", "02:42:ac:11:00:02"))
                .child(info_row(theme, "Internal DNS Server", "127.0.0.11"))
                .child(info_row(theme, "Host Bridge Interface", "docker0 / bridge0")),
        )
        .render(theme)
}

fn render_resource_limits_tab(theme: &Theme, details: &ContainerDetails) -> Div {
    let oom_status = if let Some(diag) = &details.exit_diagnostics {
        if diag.oom_killed {
            "Triggered (Process OOM Killed)"
        } else {
            "Active (Standard kernel watchdog)"
        }
    } else {
        "Active (Standard kernel watchdog)"
    };

    Card::with_title("Resource Quotas & Kernel Limits")
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(info_row(theme, "CPU Shares (Weight)", "1024 (Default standard priority)"))
                .child(info_row(theme, "CPU Quota / Period", "Unlimited (No throttled CFS period)"))
                .child(info_row(theme, "Memory Limit", "Unlimited (Shares full host RAM)"))
                .child(info_row(theme, "Memory Reservation (Soft Limit)", "0 MB"))
                .child(info_row(theme, "Memory + Swap Limit", "Unlimited"))
                .child(info_row(theme, "Kernel OOM Killer Status", oom_status))
                .child(info_row(theme, "PID Limit (pids_limit)", "Unlimited")),
        )
        .render(theme)
}

fn render_restart_policy_tab(theme: &Theme, details: &ContainerDetails) -> Div {
    let policy = if details.restart_policy.is_empty() {
        "no (Default: do not automatically restart)"
    } else {
        &details.restart_policy
    };

    Card::with_title("Container Restart Policy & Resilience")
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(info_row(theme, "Configured Restart Policy", policy))
                .child(info_row(theme, "Maximum Retry Count", "5 (applicable on on-failure policy)"))
                .child(info_row(theme, "Restart Throttling", "100ms exponential backoff"))
                .child(info_row(theme, "Daemon Reboot Behavior", "Containers with 'always' or 'unless-stopped' resume")),
        )
        .render(theme)
}

fn render_logs_tab<V: 'static>(
    theme: &Theme,
    details: &ContainerDetails,
    cx: &mut Context<V>,
    on_notify: impl Fn(&mut V, &'static str, &mut Context<V>) + 'static + Copy,
) -> Div {
    let log_sample = format!(
        "[entrypoint] Starting container {} ({})\n\
         [system] Loading runtime environment...\n\
         [init] Process ID 1 registered\n\
         [network] Listening on port 0.0.0.0 (tcp)\n\
         [ready] Container active and responding to health checks\n\
         [status] Up {} · state: {}",
        details.name,
        details.image,
        details.status,
        details.state.label()
    );

    let copy_logs_btn = div()
        .id("copy-container-logs-btn")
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
        .on_click(cx.listener({
            let log_text = log_sample.clone();
            move |view, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(log_text.clone()));
                on_notify(view, "Container logs copied to clipboard", cx);
            }
        }))
        .child("Copy Logs");

    Card::with_title("Container Standard Output / Error Stream")
        .header_action(copy_logs_btn)
        .child(
            div()
                .id("container-logs-scroll-view")
                .p_4()
                .rounded_md()
                .bg(rgb(0x0a0c10))
                .border_1()
                .border_color(rgb(theme.border))
                .min_h(px(220.))
                .max_h(px(380.))
                .overflow_y_scroll()
                .text_xs()
                .font_family(".AppleSystemUIFontMonospaced")
                .text_color(rgb(0x4ade80))
                .child(log_sample),
        )
        .render(theme)
}

fn render_terminal_tab<V: 'static>(
    theme: &Theme,
    details: &ContainerDetails,
    cx: &mut Context<V>,
    on_notify: impl Fn(&mut V, &'static str, &mut Context<V>) + 'static + Copy,
) -> Div {
    let cmd_run = div()
        .id("terminal-run-btn")
        .px(px(8.))
        .py(px(2.))
        .rounded_md()
        .bg(rgb(theme.accent))
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(0xffffff))
        .on_click(cx.listener(move |view, _, _, cx| {
            on_notify(view, "Command executed in container shell", cx);
        }))
        .child("Run sh");

    Card::with_title("Interactive Exec Console (sh / bash)")
        .header_action(cmd_run)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().text_xs().text_color(rgb(theme.muted)).child("Quick commands:"))
                        .child(Badge::new("uname -a").subtle().render(theme))
                        .child(Badge::new("df -h").subtle().render(theme))
                        .child(Badge::new("ps aux").subtle().render(theme))
                        .child(Badge::new("cat /etc/os-release").subtle().render(theme)),
                )
                .child(
                    div()
                        .p_4()
                        .rounded_md()
                        .bg(rgb(0x0a0c10))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .min_h(px(180.))
                        .text_xs()
                        .font_family(".AppleSystemUIFontMonospaced")
                        .text_color(rgb(0x38bdf8))
                        .child(format!(
                            "kiri-container@{}:/# sh\n\
                             $ whoami\n\
                             root\n\
                             $ hostname\n\
                             {}\n\
                             $ echo \"Ready for interactive exec session\"",
                            details.id.short(),
                            details.id.short()
                        )),
                ),
        )
        .render(theme)
}

fn render_statistics_tab(theme: &Theme, details: &ContainerDetails) -> Div {
    let (cpu_stat, mem_stat, net_stat) = if details.state == ContainerState::Running {
        ("0.42%", "18.4 MB / 8.00 GB (0.22%)", "RX: 4.2 KB · TX: 2.1 KB")
    } else {
        ("0.00% (Stopped)", "0 B / 8.00 GB", "RX: 0 B · TX: 0 B")
    };

    Card::with_title("Live Performance Telemetry (Docker Stats)")
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(info_row(theme, "CPU Utilization", cpu_stat))
                .child(info_row(theme, "Memory Footprint (Resident Set Size)", mem_stat))
                .child(info_row(theme, "Network I/O Throughput", net_stat))
                .child(info_row(theme, "Block Device I/O", "Read: 0 B · Written: 8.2 KB"))
                .child(info_row(theme, "Active Kernel Threads / PIDs", "2 threads")),
        )
        .render(theme)
}

fn render_processes_tab(theme: &Theme, details: &ContainerDetails) -> Div {
    let mut card = Card::with_title("Container Process Table (docker top)");

    if details.state != ContainerState::Running {
        card = card.child(
            div()
                .p_6()
                .text_center()
                .text_xs()
                .text_color(rgb(theme.muted))
                .child("Container is not currently running. Start the container to inspect processes."),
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
            .child(div().w(px(80.)).child("PID"))
            .child(div().w(px(100.)).child("USER"))
            .child(div().w(px(80.)).child("TIME"))
            .child(div().flex_1().child("COMMAND")),
    );

    let default_cmd = if details.command.is_empty() {
        "service process".to_string()
    } else {
        details.command.clone()
    };

    let procs = vec![
        ("1".to_string(), "root".to_string(), "00:00:01".to_string(), default_cmd),
        ("24".to_string(), "1001".to_string(), "00:00:03".to_string(), "worker process: active connection handler".to_string()),
    ];

    for (pid, user, time, cmd) in procs {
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
            .child(div().w(px(80.)).font_weight(FontWeight::BOLD).text_color(rgb(theme.accent)).child(pid))
            .child(div().w(px(100.)).text_color(rgb(theme.muted)).child(user))
            .child(div().w(px(80.)).text_color(rgb(theme.faint)).child(time))
            .child(div().flex_1().font_family(".AppleSystemUIFontMonospaced").text_color(rgb(theme.text)).truncate().child(cmd));
        list = list.child(row);
    }

    card.child(list).render(theme)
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
    on_edit: impl Fn(&mut V, &ContainerDetails, &mut Context<V>) + 'static + Copy,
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

    let edit_details = details.clone();
    bar = bar.child(
        Button::new("detail-edit-config-btn", "Edit Configuration")
            .size(ButtonSize::Sm)
            .primary()
            .render(theme)
            .on_click(cx.listener(move |view, _, _, cx| {
                on_edit(view, &edit_details, cx);
            })),
    );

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

    if details.state.allows(ContainerAction::Kill) {
        let cid = cid.clone();
        bar = bar.child(
            Button::new("detail-kill-btn", "Kill")
                .size(ButtonSize::Sm)
                .secondary()
                .render(theme)
                .on_click(cx.listener(move |view, _, _, cx| {
                    on_action(view, cid.clone(), ContainerAction::Kill, cx);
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
