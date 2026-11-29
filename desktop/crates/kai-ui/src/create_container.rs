//! Create Container modal dialog with interactive typing and workload presets (Redis, Node, Postgres).

use gpui::prelude::*;
use gpui::{Context, Div, ElementId, FontWeight, KeyDownEvent, SharedString, Stateful, div, px, rgb};
use kai_domain::{Container, ContainerCreateRequest, ContainerId};

use crate::components::Button;
use crate::theme::Theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkloadPreset {
    None,
    Redis,
    NodeInit,
    Postgres,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FocusedField {
    #[default]
    Image,
    Name,
    HostPort,
    ContainerPort,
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
    pub focused_field: FocusedField,
    pub selected_all: bool,
    pub editing_container_id: Option<ContainerId>,
}

impl Default for CreateContainerState {
    fn default() -> Self {
        Self {
            image: "nginx:latest".to_string(),
            name: "web-1".to_string(),
            host_port: "8080".to_string(),
            container_port: "80".to_string(),
            env_input: String::new(),
            preset: WorkloadPreset::None,
            init: true,
            focused_field: FocusedField::Image,
            selected_all: false,
            editing_container_id: None,
        }
    }
}

impl CreateContainerState {
    pub fn for_edit(container: &Container) -> Self {
        let (hp, cp) = container.ports.first().map(|p| {
            (
                p.host_port.map(|h| h.to_string()).unwrap_or_default(),
                p.container_port.to_string(),
            )
        }).unwrap_or_else(|| ("8080".into(), "80".into()));

        Self {
            image: container.image.clone(),
            name: container.name.clone(),
            host_port: hp,
            container_port: cp,
            env_input: String::new(),
            preset: WorkloadPreset::None,
            init: true,
            focused_field: FocusedField::Image,
            selected_all: false,
            editing_container_id: Some(container.id.clone()),
        }
    }
    pub fn current_field_value(&self) -> &str {
        match self.focused_field {
            FocusedField::Image => &self.image,
            FocusedField::Name => &self.name,
            FocusedField::HostPort => &self.host_port,
            FocusedField::ContainerPort => &self.container_port,
        }
    }

    pub fn current_field_value_mut(&mut self) -> &mut String {
        match self.focused_field {
            FocusedField::Image => &mut self.image,
            FocusedField::Name => &mut self.name,
            FocusedField::HostPort => &mut self.host_port,
            FocusedField::ContainerPort => &mut self.container_port,
        }
    }

    pub fn clear_current_field(&mut self) {
        self.current_field_value_mut().clear();
        self.selected_all = false;
    }

    pub fn insert_text(&mut self, text: &str) {
        if self.selected_all {
            self.current_field_value_mut().clear();
            self.selected_all = false;
        }
        let is_port = matches!(
            self.focused_field,
            FocusedField::HostPort | FocusedField::ContainerPort
        );
        let target = self.current_field_value_mut();
        if is_port {
            target.extend(text.chars().filter(|c| c.is_ascii_digit()));
        } else {
            target.push_str(text);
        }
    }

    pub fn cycle_focus_next(&mut self) {
        self.selected_all = false;
        self.focused_field = match self.focused_field {
            FocusedField::Image => FocusedField::Name,
            FocusedField::Name => FocusedField::HostPort,
            FocusedField::HostPort => FocusedField::ContainerPort,
            FocusedField::ContainerPort => FocusedField::Image,
        };
    }

    pub fn cycle_focus_prev(&mut self) {
        self.selected_all = false;
        self.focused_field = match self.focused_field {
            FocusedField::Image => FocusedField::ContainerPort,
            FocusedField::Name => FocusedField::Image,
            FocusedField::HostPort => FocusedField::Name,
            FocusedField::ContainerPort => FocusedField::HostPort,
        };
    }

    pub fn handle_key(&mut self, event: &KeyDownEvent, clipboard: Option<String>) -> bool {
        let key = event.keystroke.key.as_str();
        let is_platform = event.keystroke.modifiers.platform || event.keystroke.modifiers.control;

        // Clipboard paste: Cmd+V / Ctrl+V
        if is_platform && key == "v" {
            if let Some(text) = clipboard {
                let clean = text.trim();
                self.insert_text(clean);
                return true;
            }
            return false;
        }

        // Clear field shortcut: Cmd+Backspace / Cmd+Delete / Ctrl+U
        if is_platform && (key == "backspace" || key == "delete" || key == "u") {
            self.clear_current_field();
            return true;
        }

        // Ignore other platform shortcuts
        if is_platform {
            return false;
        }

        match key {
            "backspace" | "delete" => {
                if self.selected_all {
                    self.clear_current_field();
                    return true;
                }
                self.current_field_value_mut().pop();
                true
            }
            "tab" => {
                self.selected_all = false;
                if event.keystroke.modifiers.shift {
                    self.cycle_focus_prev();
                } else {
                    self.cycle_focus_next();
                }
                true
            }
            "down" => {
                self.selected_all = false;
                self.cycle_focus_next();
                true
            }
            "up" => {
                self.selected_all = false;
                self.cycle_focus_prev();
                true
            }
            _ => {
                // Determine character or string to insert
                let insert_str = if let Some(ch) = &event.keystroke.key_char {
                    if !ch.chars().all(|c| c.is_control()) {
                        Some(ch.as_str())
                    } else {
                        None
                    }
                } else if key == "space" {
                    Some(" ")
                } else if key.chars().count() == 1 {
                    Some(key)
                } else {
                    None
                };

                if let Some(text) = insert_str {
                    self.insert_text(text);
                    return true;
                }
                false
            }
        }
    }

    pub fn apply_quick_image(
        &mut self,
        image: &str,
        default_name: &str,
        host_port: &str,
        container_port: &str,
        preset: WorkloadPreset,
    ) {
        self.image = image.to_string();
        self.name = default_name.to_string();
        self.host_port = host_port.to_string();
        self.container_port = container_port.to_string();
        self.preset = preset;
    }

    pub fn to_request(&self) -> ContainerCreateRequest {
        let name = if self.name.trim().is_empty() {
            None
        } else {
            Some(self.name.trim().to_string())
        };

        let mut port_mappings = Vec::new();
        if let (Ok(hp), Ok(cp)) = (
            self.host_port.trim().parse::<u16>(),
            self.container_port.trim().parse::<u16>(),
        ) {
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
    on_focus: impl Fn(&mut V, FocusedField, &mut Context<V>) + 'static + Copy,
    on_clear: impl Fn(&mut V, FocusedField, &mut Context<V>) + 'static + Copy,
    on_quick_image: impl Fn(&mut V, &'static str, &'static str, &'static str, &'static str, WorkloadPreset, &mut Context<V>)
        + 'static
        + Copy,
    on_select_preset: impl Fn(&mut V, WorkloadPreset, &mut Context<V>) + 'static + Copy,
    on_key_down: impl Fn(&mut V, KeyDownEvent, &mut Context<V>) + 'static + Copy,
) -> Stateful<Div> {
    let req = state.to_request();

    let dialog = div()
        .id("create-container-dialog")
        .w(px(580.))
        .flex()
        .flex_col()
        .gap_3()
        .p_6()
        .rounded_xl()
        .border_1()
        .border_color(rgb(theme.border))
        .bg(rgb(theme.surface))
        .shadow_lg()
        .on_key_down(cx.listener(move |view, event: &KeyDownEvent, _, cx| {
            on_key_down(view, event.clone(), cx);
        }))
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
                                .child(if state.editing_container_id.is_some() {
                                    format!("Edit Container Configuration ({})", state.name)
                                } else {
                                    "Create New Container".to_string()
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.muted))
                                .child(if state.editing_container_id.is_some() {
                                    "Modify ports, image, or workload settings. Changes apply directly to Docker."
                                } else {
                                    "Type image name directly or click a quick preset below."
                                }),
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
        // Quick Image Presets Chips
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme.muted))
                        .child("QUICK IMAGE PRESETS (CLICK TO AUTO-FILL):"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(quick_chip(
                            theme,
                            "chip-nginx",
                            "nginx:latest",
                            state.image == "nginx:latest",
                            cx,
                            move |view, cx| {
                                on_quick_image(view, "nginx:latest", "web-nginx", "8080", "80", WorkloadPreset::None, cx)
                            },
                        ))
                        .child(quick_chip(
                            theme,
                            "chip-redis",
                            "⚡ redis:alpine",
                            state.image == "redis:alpine",
                            cx,
                            move |view, cx| {
                                on_quick_image(view, "redis:alpine", "cache-redis", "6379", "6379", WorkloadPreset::Redis, cx)
                            },
                        ))
                        .child(quick_chip(
                            theme,
                            "chip-postgres",
                            "postgres:16-alpine",
                            state.image == "postgres:16-alpine",
                            cx,
                            move |view, cx| {
                                on_quick_image(view, "postgres:16-alpine", "db-postgres", "5432", "5432", WorkloadPreset::None, cx)
                            },
                        ))
                        .child(quick_chip(
                            theme,
                            "chip-node",
                            "node:20-alpine",
                            state.image == "node:20-alpine",
                            cx,
                            move |view, cx| {
                                on_quick_image(view, "node:20-alpine", "node-app", "3000", "3000", WorkloadPreset::NodeInit, cx)
                            },
                        ))
                        .child(quick_chip(
                            theme,
                            "chip-python",
                            "python:3.12-alpine",
                            state.image == "python:3.12-alpine",
                            cx,
                            move |view, cx| {
                                on_quick_image(view, "python:3.12-alpine", "py-service", "8000", "8000", WorkloadPreset::None, cx)
                            },
                        )),
                ),
        )
        // Image & Name Inputs
        .child(
            div()
                .flex()
                .gap_3()
                .child(editable_field(
                    theme,
                    "field-image",
                    "Image Name *",
                    &state.image,
                    "e.g. nginx:latest",
                    state.focused_field == FocusedField::Image,
                    state.selected_all,
                    cx,
                    move |view, cx| on_focus(view, FocusedField::Image, cx),
                    move |view, cx| on_clear(view, FocusedField::Image, cx),
                ))
                .child(editable_field(
                    theme,
                    "field-name",
                    "Container Name (Optional)",
                    &state.name,
                    "e.g. my-app",
                    state.focused_field == FocusedField::Name,
                    state.selected_all,
                    cx,
                    move |view, cx| on_focus(view, FocusedField::Name, cx),
                    move |view, cx| on_clear(view, FocusedField::Name, cx),
                )),
        )
        // Port Forwarding Inputs
        .child(
            div()
                .flex()
                .gap_3()
                .child(editable_field(
                    theme,
                    "field-hport",
                    "Host Port (Localhost)",
                    &state.host_port,
                    "e.g. 8080",
                    state.focused_field == FocusedField::HostPort,
                    state.selected_all,
                    cx,
                    move |view, cx| on_focus(view, FocusedField::HostPort, cx),
                    move |view, cx| on_clear(view, FocusedField::HostPort, cx),
                ))
                .child(editable_field(
                    theme,
                    "field-cport",
                    "Container Target Port",
                    &state.container_port,
                    "e.g. 80",
                    state.focused_field == FocusedField::ContainerPort,
                    state.selected_all,
                    cx,
                    move |view, cx| on_focus(view, FocusedField::ContainerPort, cx),
                    move |view, cx| on_clear(view, FocusedField::ContainerPort, cx),
                )),
        )
        // Workload Tuning Presets Selector
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme.text))
                        .child("Kernel & Workload Presets:"),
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
                            "⚡ Redis Tuned (overcommit=1)",
                            state.preset == WorkloadPreset::Redis,
                            cx,
                            move |view, cx| on_select_preset(view, WorkloadPreset::Redis, cx),
                        ))
                        .child(preset_button(
                            theme,
                            "preset-node",
                            "Node PID 1 Init",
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
                    .child("✓ Pre-configures vm.overcommit_memory=1 and net.core.somaxconn=511 to eliminate BGSAVE fork stalls & warnings."),
            )
        })
        // Footer Buttons
        .child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .pt_3()
                .border_t_1()
                .border_color(rgb(theme.border))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.faint))
                        .child("Press Tab to cycle fields · Enter to launch"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            Button::new("cancel-create-btn", "Cancel")
                                .secondary()
                                .render(theme)
                                .on_click(cx.listener(move |view, _, _, cx| on_close(view, cx))),
                        )
                        .child(
                            Button::new(
                                "submit-create-btn",
                                if state.editing_container_id.is_some() {
                                    "Save & Apply Changes"
                                } else {
                                    "Create & Launch"
                                },
                            )
                            .primary()
                            .render(theme)
                            .on_click(cx.listener(move |view, _, _, cx| {
                                on_submit(view, req.clone(), cx);
                            })),
                        ),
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

fn editable_field<V: 'static>(
    theme: &Theme,
    field_id: &'static str,
    label: &'static str,
    value: &str,
    placeholder: &'static str,
    is_focused: bool,
    is_selected_all: bool,
    cx: &mut Context<V>,
    on_focus: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_clear: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
) -> Div {
    let border_color = if is_focused {
        theme.accent
    } else {
        theme.border
    };
    let bg_color = if is_focused {
        Theme::tint(theme.accent, 0x0c)
    } else {
        Theme::color(theme.surface)
    };

    let has_val = !value.is_empty();
    let is_highlighted = is_focused && is_selected_all && has_val;

    let text_bg = if is_highlighted {
        Theme::tint(theme.accent, 0x40)
    } else {
        Theme::color(0x00000000)
    };
    let text_color = if is_highlighted {
        rgb(theme.accent)
    } else if has_val {
        rgb(theme.text)
    } else {
        rgb(theme.faint)
    };

    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(if is_focused { rgb(theme.accent) } else { rgb(theme.muted) })
                .child(label),
        )
        .child(
            div()
                .id(field_id)
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .py(px(6.))
                .rounded_md()
                .border_1()
                .border_color(rgb(border_color))
                .bg(bg_color)
                .cursor_pointer()
                .on_click(cx.listener(move |view, _, _, cx| on_focus(view, cx)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(1.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(text_color)
                                .bg(text_bg)
                                .rounded_sm()
                                .px(if is_highlighted { px(3.) } else { px(0.) })
                                .truncate()
                                .child(if has_val { value.to_string() } else { placeholder.to_string() }),
                        )
                        .when(is_focused, |d| {
                            d.child(
                                div()
                                    .w(px(2.))
                                    .h(px(14.))
                                    .bg(rgb(theme.accent)),
                            )
                        }),
                )
                .when(has_val, |d| {
                    d.child(
                        div()
                            .id(ElementId::Name(SharedString::from(format!("clear-{field_id}"))))
                            .px_1()
                            .text_xs()
                            .text_color(rgb(theme.muted))
                            .hover(|s| s.text_color(rgb(theme.text)))
                            .on_click(cx.listener(move |view, _, _, cx| on_clear(view, cx)))
                            .child("✕"),
                    )
                }),
        )
}

fn quick_chip<V: 'static>(
    theme: &Theme,
    id: &'static str,
    label: &'static str,
    is_active: bool,
    cx: &mut Context<V>,
    on_click: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
) -> Stateful<Div> {
    let (bg, border, fg) = if is_active {
        (Theme::tint(theme.accent, 0x22), theme.accent, theme.accent)
    } else {
        (Theme::color(theme.surface_hover), theme.border, theme.muted)
    };

    div()
        .id(id)
        .px(px(8.))
        .py(px(3.))
        .rounded_md()
        .border_1()
        .border_color(rgb(border))
        .bg(bg)
        .hover(|s| s.bg(rgb(theme.surface_hover)).text_color(rgb(theme.text)))
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(fg))
        .on_click(cx.listener(move |view, _, _, cx| on_click(view, cx)))
        .child(label)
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
