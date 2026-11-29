//! Container card component for Kai dashboards and views, enhanced with Rune Kit elevation tokens.

use gpui::prelude::*;
use gpui::{AnyElement, Div, FontWeight, SharedString, div, rgb};

use crate::theme::Theme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardElevation {
    #[default]
    Flat,
    Subtle,
    Elevated,
}

#[derive(Default)]
pub struct Card {
    title: Option<SharedString>,
    header_action: Option<AnyElement>,
    elevation: CardElevation,
    hoverable: bool,
    children: Vec<AnyElement>,
}

impl std::fmt::Debug for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Card")
            .field("title", &self.title)
            .field("elevation", &self.elevation)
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
            elevation: CardElevation::Flat,
            hoverable: false,
            children: Vec::new(),
        }
    }

    pub fn elevation(mut self, elevation: CardElevation) -> Self {
        self.elevation = elevation;
        self
    }

    pub fn elevated(mut self) -> Self {
        self.elevation = CardElevation::Elevated;
        self
    }

    pub fn subtle(mut self) -> Self {
        self.elevation = CardElevation::Subtle;
        self
    }

    pub fn hoverable(mut self, hoverable: bool) -> Self {
        self.hoverable = hoverable;
        self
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
        let (bg, border) = match self.elevation {
            CardElevation::Flat => (theme.surface, theme.border),
            CardElevation::Subtle => (
                Theme::mix_oklab(theme.surface, theme.bg, 0.5),
                Theme::mix_oklab(theme.border, theme.surface, 0.4),
            ),
            CardElevation::Elevated => (
                Theme::mix_oklab(theme.surface, 0xffffff, 0.04),
                Theme::mix_oklab(theme.border, theme.accent, 0.15),
            ),
        };

        let mut card = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_lg()
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(bg));

        if self.elevation == CardElevation::Elevated {
            card = card.shadow_md();
        }

        if self.hoverable {
            card = card
                .cursor_pointer()
                .hover(|s| s.bg(rgb(Theme::mix_oklab(bg, 0xffffff, 0.06))));
        }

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
