//! Status badge and dot indicator design system component for Kai.

use gpui::prelude::*;
use gpui::{Div, FontWeight, SharedString, div, px, rgb};

use crate::theme::Theme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Muted,
    Ok,
    Warn,
    Danger,
    Accent,
    Info,
}

impl BadgeVariant {
    pub fn color(self, theme: &Theme) -> u32 {
        match self {
            Self::Ok => theme.ok,
            Self::Warn => theme.warn,
            Self::Danger => theme.danger,
            Self::Accent => theme.accent,
            Self::Info => theme.info,
            Self::Muted => theme.muted,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeStyle {
    #[default]
    Subtle,
    Pill,
    Dot,
}

#[derive(Clone, Debug)]
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
    style: BadgeStyle,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::Muted,
            style: BadgeStyle::Subtle,
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn ok(mut self) -> Self {
        self.variant = BadgeVariant::Ok;
        self
    }

    pub fn warn(mut self) -> Self {
        self.variant = BadgeVariant::Warn;
        self
    }

    pub fn danger(mut self) -> Self {
        self.variant = BadgeVariant::Danger;
        self
    }

    pub fn accent(mut self) -> Self {
        self.variant = BadgeVariant::Accent;
        self
    }

    pub fn info(mut self) -> Self {
        self.variant = BadgeVariant::Info;
        self
    }

    pub fn style(mut self, style: BadgeStyle) -> Self {
        self.style = style;
        self
    }

    pub fn pill(mut self) -> Self {
        self.style = BadgeStyle::Pill;
        self
    }

    pub fn subtle(mut self) -> Self {
        self.style = BadgeStyle::Subtle;
        self
    }

    pub fn dot(mut self) -> Self {
        self.style = BadgeStyle::Dot;
        self
    }
}

impl From<rune_kit::BadgeVariant> for BadgeVariant {
    fn from(v: rune_kit::BadgeVariant) -> Self {
        match v {
            rune_kit::BadgeVariant::Neutral => Self::Muted,
            rune_kit::BadgeVariant::Accent => Self::Accent,
            rune_kit::BadgeVariant::Subtle => Self::Info,
        }
    }
}

impl Badge {
    pub fn render(self, theme: &Theme) -> Div {
        let col = self.variant.color(theme);

        match self.style {
            BadgeStyle::Dot => div()
                .flex()
                .items_center()
                .gap(px(5.))
                .text_xs()
                .child(
                    div()
                        .size(px(7.))
                        .rounded_full()
                        .bg(rgb(col)),
                )
                .child(
                    div()
                        .text_color(rgb(col))
                        .font_weight(FontWeight::MEDIUM)
                        .child(self.label),
                ),
            BadgeStyle::Pill => div()
                .flex()
                .items_center()
                .px(px(8.))
                .py(px(2.))
                .rounded_full()
                .border_1()
                .border_color(rgb(col))
                .bg(Theme::tint(col, 0x22))
                .text_color(rgb(col))
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(self.label),
            BadgeStyle::Subtle => div()
                .flex()
                .items_center()
                .px(px(6.))
                .py(px(2.))
                .rounded_md()
                .border_1()
                .border_color(Theme::tint(col, 0x44))
                .bg(Theme::tint(col, 0x18))
                .text_color(rgb(col))
                .text_size(px(11.))
                .font_weight(FontWeight::MEDIUM)
                .child(self.label),
        }
    }
}

/// Standalone colored dot indicator.
pub fn status_dot(color_hex: u32) -> Div {
    div()
        .size(px(7.))
        .rounded_full()
        .bg(rgb(color_hex))
}
