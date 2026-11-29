//! Reusable Button design system component for Kai, enhanced with Rune Kit patterns.

use gpui::prelude::*;
use gpui::{Div, ElementId, FontWeight, SharedString, Stateful, div, px, rgb};
use rune_motion::tokens as motion;

use crate::theme::Theme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Secondary,
    Primary,
    Contrast,
    Subtle,
    Ghost,
    Danger,
}

impl From<rune_kit::ButtonVariant> for ButtonVariant {
    fn from(v: rune_kit::ButtonVariant) -> Self {
        match v {
            rune_kit::ButtonVariant::Neutral | rune_kit::ButtonVariant::Outline => Self::Secondary,
            rune_kit::ButtonVariant::Submit => Self::Primary,
            rune_kit::ButtonVariant::Contrast => Self::Contrast,
            rune_kit::ButtonVariant::Ghost
            | rune_kit::ButtonVariant::GhostMuted
            | rune_kit::ButtonVariant::GhostFaint => Self::Ghost,
            rune_kit::ButtonVariant::Danger | rune_kit::ButtonVariant::Warning => Self::Danger,
            rune_kit::ButtonVariant::Loading => Self::Secondary,
        }
    }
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
    icon: Option<SharedString>,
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
            icon: None,
            variant: ButtonVariant::Secondary,
            size: ButtonSize::Md,
            disabled: false,
            busy: false,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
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

    pub fn contrast(mut self) -> Self {
        self.variant = ButtonVariant::Contrast;
        self
    }

    pub fn subtle(mut self) -> Self {
        self.variant = ButtonVariant::Subtle;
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
        let _spring = motion::SNAP;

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
            ButtonVariant::Contrast => (
                Theme::color(theme.text),
                Theme::tint(theme.text, 0xe0),
                theme.bg,
                theme.text,
            ),
            ButtonVariant::Subtle => (
                Theme::tint(theme.accent, 0x18),
                Theme::tint(theme.accent, 0x28),
                theme.accent,
                Theme::mix_oklab(theme.border, theme.accent, 0.25),
            ),
            ButtonVariant::Ghost => (
                Theme::tint(theme.bg, 0),
                Theme::color(theme.surface_hover),
                theme.muted,
                theme.bg,
            ),
            ButtonVariant::Danger => (
                Theme::color(theme.danger),
                Theme::tint(theme.danger, 0xdf),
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
            el = el
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .active(|s| s.opacity(0.85));
        }

        if self.busy {
            el = el.child("…").child(self.label);
        } else {
            if let Some(ic) = self.icon {
                el = el.child(div().child(ic));
            }
            el = el.child(self.label);
        }

        el
    }
}
