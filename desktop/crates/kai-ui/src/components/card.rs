//! Container card component for Kai dashboards and views.

use gpui::prelude::*;
use gpui::{AnyElement, Div, FontWeight, SharedString, div, rgb};

use crate::theme::Theme;

#[derive(Default)]
pub struct Card {
    title: Option<SharedString>,
    header_action: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl std::fmt::Debug for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Card")
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

impl Card {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_title(title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            header_action: None,
            children: Vec::new(),
        }
    }

    pub fn header_action(mut self, action: impl IntoElement) -> Self {
        self.header_action = Some(action.into_any_element());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn render(self, theme: &Theme) -> Div {
        let mut card = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_lg()
            .border_1()
            .border_color(rgb(theme.border))
            .bg(rgb(theme.surface));

        if self.title.is_some() || self.header_action.is_some() {
            let mut header = div().flex().justify_between().items_center();
            if let Some(title) = self.title {
                header = header.child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme.muted))
                        .child(title.to_string().to_uppercase()),
                );
            } else {
                header = header.child(div());
            }

            if let Some(action) = self.header_action {
                header = header.child(action);
            }
            card = card.child(header);
        }

        for child in self.children {
            card = card.child(child);
        }

        card
    }
}
