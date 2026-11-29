//! Centered modal dialog component for confirmations and forms, enhanced with Rune Motion.

use gpui::prelude::*;
use gpui::{AnyElement, Div, ElementId, FontWeight, SharedString, Stateful, div, px, rgb};
use rune_motion::tokens as motion;

use crate::theme::Theme;

pub struct Modal {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    width: f32,
    children: Vec<AnyElement>,
    footer_actions: Vec<AnyElement>,
}

impl std::fmt::Debug for Modal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Modal")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("subtitle", &self.subtitle)
            .field("width", &self.width)
            .finish_non_exhaustive()
    }
}

impl Modal {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            width: 480.,
            children: Vec::new(),
            footer_actions: Vec::new(),
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn footer_action(mut self, action: impl IntoElement) -> Self {
        self.footer_actions.push(action.into_any_element());
        self
    }

    pub fn render(self, theme: &Theme) -> Stateful<Div> {
        let _spring = motion::GLIDE;

        let mut dialog = div()
            .id(self.id)
            .w(px(self.width))
            .flex()
            .flex_col()
            .rounded_xl()
            .border_1()
            .border_color(rgb(Theme::mix_oklab(theme.border, theme.surface, 0.3)))
            .bg(rgb(theme.surface))
            .shadow_lg();

        // Header
        let mut header = div()
            .flex()
            .justify_between()
            .items_start()
            .px_5()
            .pt_5()
            .pb_3()
            .border_b_1()
            .border_color(rgb(theme.border));

        let mut title_block = div().flex().flex_col().gap(px(2.));
        title_block = title_block.child(
            div()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme.text))
                .child(self.title),
        );
        if let Some(sub) = self.subtitle {
            title_block = title_block.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.muted))
                    .child(sub),
            );
        }
        header = header.child(title_block);

        dialog = dialog.child(header);

        // Body
        let mut body = div()
            .flex()
            .flex_col()
            .gap_3()
            .px_5()
            .py_4()
            .text_sm()
            .text_color(rgb(theme.text));
        for child in self.children {
            body = body.child(child);
        }
        dialog = dialog.child(body);

        // Footer
        if !self.footer_actions.is_empty() {
            let mut footer = div()
                .flex()
                .justify_end()
                .items_center()
                .gap_2()
                .px_5()
                .py_3()
                .border_t_1()
                .border_color(rgb(theme.border))
                .bg(rgb(Theme::mix_oklab(theme.sidebar, theme.surface, 0.5)));

            for act in self.footer_actions {
                footer = footer.child(act);
            }
            dialog = dialog.child(footer);
        }

        // Backdrop wrapper
        div()
            .id("modal-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(Theme::tint(theme.bg, 0xd0))
            .child(dialog)
    }
}
