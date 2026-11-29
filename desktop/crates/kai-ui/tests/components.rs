//! Headless GPUI tests for the Kai Design System components.

use gpui::prelude::*;
use gpui::{Context, TestApp, Window, div};
use kai_ui::components::{
    Badge, BadgeVariant, Button, ButtonSize, Card, Modal, NoticeBanner, SplitPanel, TextInput,
    status_dot,
};
use kai_ui::theme::Theme;

struct ComponentGallery {
    theme: Theme,
}

impl Render for ComponentGallery {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            // Buttons
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("btn-primary", "Save")
                            .primary()
                            .size(ButtonSize::Lg)
                            .render(theme),
                    )
                    .child(
                        Button::new("btn-sec", "Cancel")
                            .secondary()
                            .size(ButtonSize::Md)
                            .render(theme),
                    )
                    .child(
                        Button::new("btn-danger", "Delete")
                            .danger()
                            .size(ButtonSize::Sm)
                            .render(theme),
                    )
                    .child(Button::new("btn-ghost", "Close").ghost().render(theme))
                    .child(Button::new("btn-busy", "Starting").busy(true).render(theme))
                    .child(
                        Button::new("btn-disabled", "Disabled")
                            .disabled(true)
                            .render(theme),
                    ),
            )
            // Badges
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(Badge::new("Running").ok().pill().render(theme))
                    .child(Badge::new("Paused").warn().subtle().render(theme))
                    .child(Badge::new("Dead").danger().dot().render(theme))
                    .child(Badge::new("Agent").accent().render(theme))
                    .child(Badge::new("Exited").variant(BadgeVariant::Muted).render(theme))
                    .child(status_dot(theme.ok)),
            )
            // Card
            .child(
                Card::with_title("Engine Status")
                    .header_action(div().child("Online"))
                    .child(div().child("Kiri 0.2.3"))
                    .child(div().child("Docker API 1.45"))
                    .render(theme),
            )
            // Inputs
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        TextInput::search("search-bar", "Search containers, images…")
                            .value("nginx")
                            .width(300.)
                            .render(theme),
                    )
                    .child(
                        TextInput::new("name-input", "Enter container name")
                            .disabled(true)
                            .render(theme),
                    ),
            )
            // Notice Banners
            .child(NoticeBanner::done("Started container 'web'").render(theme))
            .child(NoticeBanner::failed("Failed to connect to Kiri").render(theme))
            .child(NoticeBanner::warning("Engine memory usage is high").render(theme))
            .child(NoticeBanner::info("New update available").render(theme))
            // Split Panel
            .child(
                SplitPanel::horizontal(
                    div().child("Left Pane"),
                    SplitPanel::vertical(
                        div().child("Top Workspace"),
                        div().child("Bottom Terminal"),
                    )
                    .render(theme),
                )
                .divider_size(2.0)
                .render(theme),
            )
            // Modal dialog
            .child(
                Modal::new("modal-confirm", "Remove Container")
                    .subtitle("This action is permanent and cannot be undone.")
                    .width(480.)
                    .child(div().child("Are you sure you want to delete container 'web'?"))
                    .footer_action(Button::new("cancel-btn", "Cancel").secondary().render(theme))
                    .footer_action(Button::new("confirm-btn", "Confirm Remove").danger().render(theme))
                    .render(theme),
            )
    }
}

#[test]
fn component_gallery_renders_dark_theme_without_panicking() {
    let mut app = TestApp::new();
    let window = app.open_window(|_, _| ComponentGallery {
        theme: Theme::DARK,
    });
    app.run_until_parked();
    window.read(|gallery, _| {
        assert_eq!(gallery.theme, Theme::DARK);
    });
}

#[test]
fn component_gallery_renders_light_theme_without_panicking() {
    let mut app = TestApp::new();
    let window = app.open_window(|_, _| ComponentGallery {
        theme: Theme::LIGHT,
    });
    app.run_until_parked();
    window.read(|gallery, _| {
        assert_eq!(gallery.theme, Theme::LIGHT);
    });
}
