//! Create Container modal dialog with workload presets (Redis, Node, Postgres).

use gpui::prelude::*;
use gpui::{Context, Div, FontWeight, Stateful, div, px, rgb};
use kai_domain::ContainerCreateRequest;

use crate::components::{Button, TextInput};
use crate::theme::Theme;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkloadPreset {
    None,
    Redis,
    NodeInit,
    Postgres,
}

#[derive(Clone, Debug)]
pub struct CreateContainerState {
    pub image: String,
    pub name: String,
    pub host_port: String,
    pub container_port: String,
    pub env_input: String,
    pub preset: WorkloadPreset,
    pub init: bool,
}

impl Default for CreateContainerState {
    fn default() -> Self {
        Self {
            image: "nginx:latest".to_string(),
            name: String::new(),
            host_port: "8080".to_string(),
            container_port: "80".to_string(),
            env_input: String::new(),
            preset: WorkloadPreset::None,
            init: true,
        }
    }
}

impl CreateContainerState {
    pub fn to_request(&self) -> ContainerCreateRequest {
        let name = if self.name.trim().is_empty() {
            None
        } else {
            Some(self.name.trim().to_string())
        };

        let mut port_mappings = Vec::new();
        if let (Ok(hp), Ok(cp)) = (self.host_port.trim().parse::<u16>(), self.container_port.trim().parse::<u16>()) {
            port_mappings.push((hp, cp));
        }

        let mut env_vars = Vec::new();
        for line in self.env_input.lines() {
            if let Some((k, v)) = line.split_once('=') {
                env_vars.push((k.trim().to_string(), v.trim().to_string()));
            }
        }

        let mut sysctls = Vec::new();
        if self.preset == WorkloadPreset::Redis {
            sysctls.push(("vm.overcommit_memory".to_string(), "1".to_string()));
            sysctls.push(("net.core.somaxconn".to_string(), "511".to_string()));
        }

        ContainerCreateRequest {
            image: self.image.trim().to_string(),
            name,
            port_mappings,
            env_vars,
            sysctls,
            init: self.init || self.preset == WorkloadPreset::NodeInit,
        }
    }
}

pub fn render_create_container_modal<V: 'static>(
    theme: &Theme,
    state: &CreateContainerState,
    cx: &mut Context<V>,
    on_submit: impl Fn(&mut V, ContainerCreateRequest, &mut Context<V>) + 'static + Copy,
    on_close: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_select_preset: impl Fn(&mut V, WorkloadPreset, &mut Context<V>) + 'static + Copy,
) -> Stateful<Div> {
    let req = state.to_request();

    let dialog = div()
        .id("create-container-dialog")
        .w(px(560.))
        .flex()
        .flex_col()
        .gap_3()
        .p_6()
        .rounded_xl()
        .border_1()
        .border_color(rgb(theme.border))
        .bg(rgb(theme.surface))
        .shadow_lg()
        // Header
        .child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .border_b_1()
                .border_color(rgb(theme.border))
                .pb_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme.text))
                                .child("Create New Container"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.muted))
                                .child("Launch an isolated workload with port mapping and kernel tuning presets."),
                        ),
                )
                .child(
                    div()
                        .id("close-create-btn")
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .cursor_pointer()
                        .text_xs()
                        .text_color(rgb(theme.muted))
                        .hover(|s| s.text_color(rgb(theme.text)))
                        .on_click(cx.listener(move |view, _, _, cx| on_close(view, cx)))
                        .child("✕"),
                ),
        )
        // Image & Name
        .child(
            div()
                .flex()
                .gap_3()
                .child(
                    form_field(
                        theme,
                        "Image Name *",
                        TextInput::new("create-img-input", "e.g. nginx:latest, redis:alpine")
                            .value(&state.image)
                            .render(theme),
                    ),
                )
                .child(
                    form_field(
                        theme,
                        "Container Name (Optional)",
                        TextInput::new("create-name-input", "e.g. web-app")
                            .value(&state.name)
                            .render(theme),
                    ),
                ),
        )
        // Port Forwarding
        .child(
            div()
                .flex()
                .gap_3()
                .child(
                    form_field(
                        theme,
                        "Host Port",
                        TextInput::new("create-hport-input", "8080")
                            .value(&state.host_port)
                            .render(theme),
                    ),
                )
                .child(
                    form_field(
                        theme,
                        "Container Port",
                        TextInput::new("create-cport-input", "80")
                            .value(&state.container_port)
                            .render(theme),
                    ),
                ),
        )
        // Workload Tuning Presets
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme.text))
                        .child("Workload Kernel Tuning Presets"),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(preset_button(
                            theme,
                            "preset-none",
                            "Standard",
                            state.preset == WorkloadPreset::None,
                            cx,
                            move |view, cx| on_select_preset(view, WorkloadPreset::None, cx),
                        ))
                        .child(preset_button(
                            theme,
                            "preset-redis",
                            "⚡ Redis Tuned",
                            state.preset == WorkloadPreset::Redis,
                            cx,
                            move |view, cx| on_select_preset(view, WorkloadPreset::Redis, cx),
                        ))
                        .child(preset_button(
                            theme,
                            "preset-node",
                            "Node.js PID 1 Init",
                            state.preset == WorkloadPreset::NodeInit,
                            cx,
                            move |view, cx| on_select_preset(view, WorkloadPreset::NodeInit, cx),
                        )),
                ),
        )
        // Redis preset explanation banner
        .when(state.preset == WorkloadPreset::Redis, |d| {
            d.child(
                div()
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(Theme::tint(theme.accent, 0x18))
                    .border_1()
                    .border_color(Theme::tint(theme.accent, 0x44))
                    .text_xs()
                    .text_color(rgb(theme.accent))
                    .child("Applies: --sysctl vm.overcommit_memory=1 --sysctl net.core.somaxconn=511 (Eliminates BGSAVE memory failure & backlog warnings)"),
            )
        })
        // Footer Buttons
        .child(
            div()
                .flex()
                .justify_end()
                .items_center()
                .gap_3()
                .pt_3()
                .border_t_1()
                .border_color(rgb(theme.border))
                .child(
                    Button::new("cancel-create-btn", "Cancel")
                        .secondary()
                        .render(theme)
                        .on_click(cx.listener(move |view, _, _, cx| on_close(view, cx))),
                )
                .child(
                    Button::new("submit-create-btn", "Create & Launch")
                        .primary()
                        .render(theme)
                        .on_click(cx.listener(move |view, _, _, cx| {
                            on_submit(view, req.clone(), cx);
                        })),
                ),
        );

    // Backdrop wrapper
    div()
        .id("create-container-backdrop")
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(Theme::tint(theme.bg, 0xd0))
        .child(dialog)
}

fn form_field(theme: &Theme, label: &'static str, input: impl IntoElement) -> Div {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(theme.muted))
                .child(label),
        )
        .child(input)
}

fn preset_button<V: 'static>(
    theme: &Theme,
    id: &'static str,
    label: &'static str,
    active: bool,
    cx: &mut Context<V>,
    on_click: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
) -> Stateful<Div> {
    let (bg, border, fg) = if active {
        (Theme::tint(theme.accent, 0x22), theme.accent, theme.accent)
    } else {
        (Theme::color(theme.surface), theme.border, theme.muted)
    };

    div()
        .id(id)
        .px(px(8.))
        .py(px(4.))
        .rounded_md()
        .border_1()
        .border_color(rgb(border))
        .bg(bg)
        .hover(|s| s.bg(rgb(theme.surface_hover)))
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(fg))
        .on_click(cx.listener(move |view, _, _, cx| on_click(view, cx)))
        .child(label)
}
