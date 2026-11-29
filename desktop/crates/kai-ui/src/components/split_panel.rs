//! Split panel layout component for multi-pane views and sidebars, following Rune Kit SplitView patterns.

use gpui::prelude::*;
use gpui::{AnyElement, Div, div, px, rgb};

use crate::theme::Theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitDirection {
    Horizontal,
    Vertical,
}

pub struct SplitPanel {
    direction: SplitDirection,
    first: AnyElement,
    second: AnyElement,
    divider_size: f32,
}

impl std::fmt::Debug for SplitPanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SplitPanel")
            .field("direction", &self.direction)
            .field("divider_size", &self.divider_size)
            .finish_non_exhaustive()
    }
}

impl SplitPanel {
    pub fn horizontal(first: impl IntoElement, second: impl IntoElement) -> Self {
        Self {
            direction: SplitDirection::Horizontal,
            first: first.into_any_element(),
            second: second.into_any_element(),
            divider_size: 1.0,
        }
    }

    pub fn vertical(first: impl IntoElement, second: impl IntoElement) -> Self {
        Self {
            direction: SplitDirection::Vertical,
            first: first.into_any_element(),
            second: second.into_any_element(),
            divider_size: 1.0,
        }
    }

    pub fn divider_size(mut self, size: f32) -> Self {
        self.divider_size = size;
        self
    }

    pub fn render(self, theme: &Theme) -> Div {
        match self.direction {
            SplitDirection::Horizontal => div()
                .flex()
                .flex_row()
                .size_full()
                .child(self.first)
                .child(
                    div()
                        .w(px(self.divider_size))
                        .h_full()
                        .bg(rgb(theme.border))
                        .hover(|s| s.bg(rgb(theme.accent))),
                )
                .child(self.second),
            SplitDirection::Vertical => div()
                .flex()
                .flex_col()
                .size_full()
                .child(self.first)
                .child(
                    div()
                        .h(px(self.divider_size))
                        .w_full()
                        .bg(rgb(theme.border))
                        .hover(|s| s.bg(rgb(theme.accent))),
                )
                .child(self.second),
        }
    }
}
