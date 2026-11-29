//! Text and search input component for Kai.

use gpui::prelude::*;
use gpui::{ElementId, SharedString, Stateful, Div, div, px, rgb};

use crate::theme::Theme;

#[derive(Clone, Debug)]
pub struct TextInput {
    id: ElementId,
    placeholder: SharedString,
    value: SharedString,
    is_search: bool,
    width: Option<f32>,
    disabled: bool,
}

impl TextInput {
    pub fn new(id: impl Into<ElementId>, placeholder: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            placeholder: placeholder.into(),
            value: SharedString::default(),
            is_search: false,
            width: None,
            disabled: false,
        }
    }

    pub fn search(id: impl Into<ElementId>, placeholder: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            placeholder: placeholder.into(),
            value: SharedString::default(),
            is_search: true,
            width: None,
            disabled: false,
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn render(self, theme: &Theme) -> Stateful<Div> {
        let has_value = !self.value.is_empty();

        let mut container = div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(6.))
            .px_3()
            .py(px(4.))
            .rounded_md()
            .border_1()
            .border_color(rgb(theme.border))
            .bg(rgb(theme.surface))
            .text_sm()
            .text_color(rgb(theme.text));

        if let Some(w) = self.width {
            container = container.w(px(w));
        } else {
            container = container.flex_1();
        }

        if self.disabled {
            container = container.opacity(0.5);
        }

        if self.is_search {
            container = container.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.faint))
                    .child("⌕"),
            );
        }

        let content = if has_value {
            div()
                .flex_1()
                .truncate()
                .text_color(rgb(theme.text))
                .child(self.value)
        } else {
            div()
                .flex_1()
                .truncate()
                .text_color(rgb(theme.faint))
                .child(self.placeholder)
        };

        container = container.child(content);

        container
    }
}
