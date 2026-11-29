//! Redesigned, information-dense Overview dashboard for Kai.

pub mod container_card;
pub mod engine_card;
pub mod infra_ai_cards;
pub mod quick_actions;
pub mod recent_activity;
pub mod resource_card;
pub mod running_containers;

use gpui::prelude::*;
use gpui::{AnyElement, Context, div, px};
use kai_application::{ActivityFeed, EngineStatus};
use kai_domain::{
    AiSessionSummary, Container, ContainerAction, ContainerId, ContainerStatsSummary, ImageSummary,
    NetworkSummary, OverviewSnapshot, ResourceMetrics,
};

use crate::model::Section;
use crate::theme::Theme;

pub fn render_overview_dashboard<V: 'static>(
    theme: &Theme,
    status: Option<&EngineStatus>,
    stats: &ContainerStatsSummary,
    containers: &[Container],
    busy_ids: &std::collections::HashSet<ContainerId>,
    activity: &ActivityFeed,
    starting_engine: bool,
    can_start_engine: bool,
    show_stopped: bool,
    cx: &mut Context<V>,
    on_refresh: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_start_engine: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_toggle_stopped: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_toggle_palette: impl Fn(&mut V, &mut Context<V>) + 'static + Copy,
    on_show_section: impl Fn(&mut V, Section, &mut Context<V>) + 'static + Copy,
    on_container_action: impl Fn(&mut V, ContainerId, ContainerAction, &mut Context<V>) + 'static + Copy,
    on_edit_container: impl Fn(&mut V, &Container, &mut Context<V>) + 'static + Copy,
    on_notify: impl Fn(&mut V, &'static str, &mut Context<V>) + 'static + Copy,
) -> AnyElement {
    let dummy_snapshot = OverviewSnapshot {
        engine_info: match status {
            Some(EngineStatus::Connected(i)) => Some(i.clone()),
            _ => None,
        },
        container_stats: *stats,
        running_containers: containers.iter().filter(|c| c.state.is_active()).cloned().collect(),
        resources: ResourceMetrics::unavailable(
            "Host daemon metrics API active in Phase 11",
        ),
        images: ImageSummary::active(containers.len().max(2), 180 * 1024 * 1024),
        networks: NetworkSummary::unavailable("Phase 5"),
        ai_sessions: AiSessionSummary::unavailable("Phase 8"),
        recent_activity: Vec::new(),
        last_refreshed: std::time::SystemTime::now(),
    };

    // ROW 1: Engine Status | Container Summary | Resource Usage
    let row1 = div()
        .flex()
        .gap_4()
        .child(
            div().flex_1().min_w(px(0.)).child(
                engine_card::render_engine_card(
                    theme,
                    status,
                    starting_engine,
                    can_start_engine,
                    cx,
                    on_start_engine,
                ),
            ),
        )
        .child(
            div().flex_1().min_w(px(0.)).child(
                container_card::render_container_card(
                    theme,
                    stats,
                    cx,
                    on_show_section,
                ),
            ),
        )
        .child(
            div().flex_1().min_w(px(0.)).child(
                resource_card::render_resource_card(theme, &dummy_snapshot.resources),
            ),
        );

    // ROW 2: Quick Actions Bar
    let row2 = quick_actions::render_quick_actions(
        theme,
        can_start_engine,
        show_stopped,
        cx,
        on_refresh,
        on_start_engine,
        on_toggle_stopped,
        on_toggle_palette,
        on_show_section,
    );

    // ROW 3: Running Containers | Recent Activity
    let row3 = div()
        .flex()
        .gap_4()
        .child(
            div().flex_1().min_w(px(0.)).child(
                running_containers::render_running_containers(
                    theme,
                    containers,
                    busy_ids,
                    cx,
                    on_container_action,
                    on_show_section,
                    on_edit_container,
                ),
            ),
        )
        .child(
            div().w(px(320.)).min_w(px(280.)).child(
                recent_activity::render_recent_activity(theme, activity),
            ),
        );

    // ROW 4: Image Cache | Network Overview | Active AI Sessions
    let row4 = infra_ai_cards::render_infra_ai_row(
        theme,
        &dummy_snapshot.images,
        &dummy_snapshot.networks,
        &dummy_snapshot.ai_sessions,
        cx,
        on_show_section,
        on_notify,
    );

    // Root scrollable dashboard container
    div()
        .id("overview-dashboard")
        .flex()
        .flex_col()
        .gap_4()
        .p_6()
        .overflow_y_scroll()
        .flex_1()
        .child(row1)
        .child(row2)
        .child(row3)
        .child(row4)
        .into_any_element()
}
