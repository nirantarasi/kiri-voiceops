//! Banner notification component for alerts, successes, and errors, enhanced with Rune Motion.

use gpui::prelude::*;
use gpui::{AnyElement, Div, ElementId, SharedString, div, px, rgb};
use rune_motion::tokens as motion;

use crate::theme::Theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    Done,
    Failed,
    Warning,
    Info,
}

impl NoticeKind {
    pub fn color(self, theme: &Theme) -> u32 {
        match self {
            Self::Done => theme.ok,
            Self::Failed => theme.danger,
            Self::Warning => theme.warn,
            Self::Info => theme.accent,
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Done => "✓",
            Self::Failed => "✕",
            Self::Warning => "⚠",
            Self::Info => "ℹ",
        }
    }
}

pub struct NoticeBanner {
    kind: NoticeKind,
    text: SharedString,
    dismiss_id: Option<ElementId>,
    action: Option<AnyElement>,
}

impl std::fmt::Debug for NoticeBanner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NoticeBanner")
            .field("kind", &self.kind)
            .field("text", &self.text)
            .field("dismiss_id", &self.dismiss_id)
            .finish_non_exhaustive()
    }
}

impl NoticeBanner {
    pub fn new(kind: NoticeKind, text: impl Into<SharedString>) -> Self {
        Self {
            kind,
            text: text.into(),
            dismiss_id: None,
            action: None,
        }
    }

    pub fn done(text: impl Into<SharedString>) -> Self {
        Self::new(NoticeKind::Done, text)
    }

    pub fn failed(text: impl Into<SharedString>) -> Self {
        Self::new(NoticeKind::Failed, text)
    }

    pub fn warning(text: impl Into<SharedString>) -> Self {
        Self::new(NoticeKind::Warning, text)
    }

    pub fn info(text: impl Into<SharedString>) -> Self {
        Self::new(NoticeKind::Info, text)
    }

    pub fn dismissible(mut self, id: impl Into<ElementId>) -> Self {
        self.dismiss_id = Some(id.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn render(self, theme: &Theme) -> Div {
        let _curve = motion::CSS_ENTER;
        let col = self.kind.color(theme);

        let mut row = div()
            .mx_6()
            .mt_3()
            .px_3()
            .py_2()
            .flex()
            .justify_between()
            .items_center()
            .rounded_md()
            .border_1()
            .border_color(rgb(col))
            .bg(Theme::tint(col, 0x1f))
            .text_sm()
            .text_color(rgb(theme.text))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .text_color(rgb(col))
                            .child(self.kind.icon()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(self.text),
                    ),
            );

        if let Some(act) = self.action {
            row = row.child(act);
        }

        row
    }
}
