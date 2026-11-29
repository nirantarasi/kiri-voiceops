//! Compact table of currently running containers for Overview dashboard.

use gpui::prelude::*;
use gpui::{Context, Div, FontWeight, div, px, rgb};
use kai_domain::{Container, ContainerAction, ContainerId, ContainerState};

use crate::components::{Button, ButtonSize, Card, status_dot};
use crate::model::Section;
use crate::theme::Theme;

pub fn render_running_containers<V: 'static>(
    theme: &Theme,
    containers: &[Container],
    busy_ids: &std::collections::HashSet<ContainerId>,
    cx: &mut Context<V>,
    on_action: impl Fn(&mut V, ContainerId, ContainerAction, &mut Context<V>) + 'static + Copy,
    on_show_containers: impl Fn(&mut V, Section, &mut Context<V>) + 'static + Copy,
    on_edit_container: impl Fn(&mut V, &Container, &mut Context<V>) + 'static + Copy,
) -> Div {
    let running: Vec<&Container> = containers
        .iter()
        .filter(|c| c.state.is_active())
        .take(5)
        .collect();

    let header_link = div()
        .id("view-all-workloads-btn")
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(theme.accent))
        .hover(|s| s.underline())
        .on_click(cx.listener(move |view, _, _, cx| {
            on_show_containers(view, Section::Containers, cx);
        }))
        .child("View All Containers ⌘2");

    let mut card = Card::with_title("Running Workloads").header_action(header_link);

    if running.is_empty() {
        card = card.child(
            div()
                .p_6()
                .text_center()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme.muted))
                        .child("No running containers"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.faint))
                        .child("Start an existing container or run a new one using `kiri run`."),
                ),
        );
        return card.render(theme);
    }

    // Compact Table
    let mut table = div().flex().flex_col().gap(px(1.));

    // Table header row
    table = table.child(
        div()
            .flex()
            .items_center()
            .px_3()
            .pb_1()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(theme.faint))
            .child(div().w(px(160.)).child("NAME"))
            .child(div().w(px(140.)).child("IMAGE"))
            .child(div().w(px(110.)).child("PORTS"))
            .child(div().w(px(80.)).child("STATUS"))
            .child(div().flex_1().text_right().child("ACTIONS")),
    );

    for c in running {
        let cid = c.id.clone();
        let is_busy = busy_ids.contains(&c.id);

        let ports_str = c
            .ports
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        let ports_display = if ports_str.is_empty() {
            "-".to_string()
        } else {
            ports_str
        };

        let mut actions_col = div().flex().justify_end().items_center().gap_1();

        if is_busy {
            actions_col = actions_col.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.muted))
                    .child("Working…"),
            );
        } else {
            let cid_stop = cid.clone();
            actions_col = actions_col.child(
                Button::new(format!("ov-stop-{}", cid.as_str()), "Stop")
                    .size(ButtonSize::Sm)
                    .secondary()
                    .render(theme)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        on_action(view, cid_stop.clone(), ContainerAction::Stop, cx);
                    })),
            );

            let cid_restart = cid.clone();
            actions_col = actions_col.child(
                Button::new(format!("ov-rst-{}", cid.as_str()), "Restart")
                    .size(ButtonSize::Sm)
                    .secondary()
                    .render(theme)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        on_action(view, cid_restart.clone(), ContainerAction::Restart, cx);
                    })),
            );

            let edit_container = (*c).clone();
            actions_col = actions_col.child(
                Button::new(format!("ov-edit-{}", cid.as_str()), "Edit")
                    .size(ButtonSize::Sm)
                    .secondary()
                    .render(theme)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        on_edit_container(view, &edit_container, cx);
                    })),
            );
        }

        let state_col = if c.state == ContainerState::Running {
            theme.ok
        } else {
            theme.warn
        };

        let row = div()
            .flex()
            .items_center()
            .px_3()
            .py_2()
            .rounded_md()
            .hover(|s| s.bg(rgb(theme.surface_hover)))
            .border_t_1()
            .border_color(rgb(theme.border))
            .text_xs()
            .child(
                div()
                    .w(px(160.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(status_dot(state_col))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text))
                            .truncate()
                            .child(c.name.clone()),
                    ),
            )
            .child(
                div()
                    .w(px(140.))
                    .text_color(rgb(theme.muted))
                    .truncate()
                    .child(c.image.clone()),
            )
            .child(
                div()
                    .w(px(110.))
                    .text_color(rgb(theme.muted))
                    .truncate()
                    .child(ports_display),
            )
            .child(
                div()
                    .w(px(80.))
                    .text_color(rgb(theme.faint))
                    .truncate()
                    .child(c.state.label().to_string()),
            )
            .child(div().flex_1().child(actions_col));

        table = table.child(row);
    }

    card.child(table).render(theme)
}
