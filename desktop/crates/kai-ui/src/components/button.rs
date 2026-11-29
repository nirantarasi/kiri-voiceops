//! Reusable Button design system component for Kai.

use gpui::prelude::*;
use gpui::{ElementId, FontWeight, SharedString, Stateful, Div, div, px, rgb};

use crate::theme::Theme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Secondary,
    Primary,
    Ghost,
    Danger,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[derive(Clone, Debug)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    busy: bool,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::Secondary,
            size: ButtonSize::Md,
            disabled: false,
            busy: false,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn primary(mut self) -> Self {
        self.variant = ButtonVariant::Primary;
        self
    }

    pub fn secondary(mut self) -> Self {
        self.variant = ButtonVariant::Secondary;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.variant = ButtonVariant::Ghost;
        self
    }

    pub fn danger(mut self) -> Self {
        self.variant = ButtonVariant::Danger;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub fn render(self, theme: &Theme) -> Stateful<Div> {
        let (bg, hover_bg, fg, border) = match self.variant {
            ButtonVariant::Primary => (
                Theme::color(theme.accent),
                Theme::tint(theme.accent, 0xdf),
                theme.accent_text,
                theme.accent,
            ),
            ButtonVariant::Secondary => (
                Theme::tint(theme.accent, 0),
                Theme::color(theme.surface_hover),
                theme.text,
                theme.border,
            ),
            ButtonVariant::Ghost => (
                Theme::tint(theme.bg, 0),
                Theme::color(theme.surface_hover),
                theme.muted,
                theme.bg,
            ),
            ButtonVariant::Danger => (
                Theme::color(theme.danger),
                Theme::color(theme.danger),
                theme.danger_text,
                theme.danger,
            ),
        };

        let (py, px_pad) = match self.size {
            ButtonSize::Sm => (px(3.), px(8.)),
            ButtonSize::Md => (px(5.), px(12.)),
            ButtonSize::Lg => (px(8.), px(16.)),
        };

        let mut el = div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .px(px_pad)
            .py(py)
            .rounded_md()
            .border_1()
            .border_color(rgb(border))
            .bg(bg)
            .text_color(rgb(fg))
            .font_weight(FontWeight::MEDIUM);

        el = match self.size {
            ButtonSize::Sm => el.text_xs(),
            ButtonSize::Md => el.text_sm(),
            ButtonSize::Lg => el.text_base(),
        };

        if self.disabled {
            el = el.opacity(0.5);
        } else {
            el = el.cursor_pointer().hover(move |s| s.bg(hover_bg));
        }

        if self.busy {
            el = el.child("…").child(self.label);
        } else {
            el = el.child(self.label);
        }

        el
    }
}
