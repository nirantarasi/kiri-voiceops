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
    focused: bool,
    selected_all: bool,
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
            focused: false,
            selected_all: false,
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
            focused: false,
            selected_all: false,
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

    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    pub fn selected_all(mut self, selected: bool) -> Self {
        self.selected_all = selected;
        self
    }

    pub fn render(self, theme: &Theme) -> Stateful<Div> {
        let has_value = !self.value.is_empty();
        let border_col = if self.focused { theme.accent } else { theme.border };
        let bg_col = if self.focused {
            Theme::tint(theme.accent, 0x0c)
        } else {
            Theme::color(theme.surface)
        };

        let mut container = div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(6.))
            .px_3()
            .py(px(4.))
            .rounded_md()
            .border_1()
            .border_color(rgb(border_col))
            .bg(bg_col)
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
                    .text_color(if self.focused { rgb(theme.accent) } else { rgb(theme.faint) })
                    .child("⌕"),
            );
        }

        let is_highlighted = self.focused && self.selected_all && has_value;
        let text_bg = if is_highlighted {
            Theme::tint(theme.accent, 0x40)
        } else {
            Theme::color(0x00000000)
        };
        let text_color = if is_highlighted {
            rgb(theme.accent)
        } else if has_value {
            rgb(theme.text)
        } else {
            rgb(theme.faint)
        };

        let content = if has_value {
            div()
                .flex_1()
                .truncate()
                .text_color(text_color)
                .bg(text_bg)
                .rounded_sm()
                .px(if is_highlighted { px(3.) } else { px(0.) })
                .child(self.value)
        } else {
            div()
                .flex_1()
                .truncate()
                .text_color(rgb(theme.faint))
                .child(self.placeholder)
        };

        container = container.child(content);

        if self.focused {
            container = container.child(
                div()
                    .w(px(2.))
                    .h(px(14.))
                    .bg(rgb(theme.accent)),
            );
        }

        container
    }
}
