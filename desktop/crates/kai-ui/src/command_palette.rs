//! Global Command Palette (⌘K) modal dialog for Kai Desktop.

use gpui::prelude::*;
use gpui::{
    Context, Div, ElementId, FontWeight, KeyDownEvent, SharedString, Stateful,
    div, px, rgb,
};
use kai_application::SearchService;
use kai_domain::{Container, SearchCategory, SearchItem};

use crate::theme::Theme;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandPaletteAction {
    Navigate(String),
    ExecuteQuickAction(String),
    SelectContainer(String),
    Close,
}

#[derive(Clone, Debug)]
pub struct CommandPalette {
    query: String,
    selected_index: usize,
    scroll_offset: usize,
    results: Vec<SearchItem>,
}

impl CommandPalette {
    pub const WINDOW_SIZE: usize = 7;

    pub fn new(containers: &[Container]) -> Self {
        let results = SearchService::search("", containers);
        Self {
            query: String::new(),
            selected_index: 0,
            scroll_offset: 0,
            results,
        }
    }

    pub fn set_query(&mut self, query: &str, containers: &[Container]) {
        self.query = query.to_owned();
        self.results = SearchService::search(query, containers);
        self.selected_index = 0;
        self.scroll_offset = 0;
    }

    pub fn select_next(&mut self) {
        if !self.results.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.results.len();
            self.adjust_scroll();
        }
    }

    pub fn select_prev(&mut self) {
        if !self.results.is_empty() {
            if self.selected_index == 0 {
                self.selected_index = self.results.len() - 1;
            } else {
                self.selected_index -= 1;
            }
            self.adjust_scroll();
        }
    }

    fn adjust_scroll(&mut self) {
        if self.results.is_empty() {
            self.scroll_offset = 0;
            return;
        }
        if self.selected_index < self.scroll_offset {
            self.scroll_offset = self.selected_index;
        } else if self.selected_index >= self.scroll_offset + Self::WINDOW_SIZE {
            self.scroll_offset = self.selected_index - Self::WINDOW_SIZE + 1;
        }
    }

    pub fn selected_item(&self) -> Option<&SearchItem> {
        self.results.get(self.selected_index)
    }

    pub fn handle_key(&mut self, event: &KeyDownEvent, containers: &[Container]) -> bool {
        let key = event.keystroke.key.as_str();
        let is_platform = event.keystroke.modifiers.platform || event.keystroke.modifiers.control;
        if is_platform {
            return false;
        }

        match key {
            "backspace" | "delete" => {
                if !self.query.is_empty() {
                    let mut q = self.query.clone();
                    q.pop();
                    self.set_query(&q, containers);
                    return true;
                }
                false
            }
            "tab" => false,
            _ => {
                let insert_str = if let Some(ch) = &event.keystroke.key_char {
                    if !ch.chars().all(|c| c.is_control()) {
                        Some(ch.as_str())
                    } else {
                        None
                    }
                } else if key == "space" {
                    Some(" ")
                } else if key.chars().count() == 1 {
                    Some(key)
                } else {
                    None
                };

                if let Some(text) = insert_str {
                    let mut q = self.query.clone();
                    q.push_str(text);
                    self.set_query(&q, containers);
                    return true;
                }
                false
            }
        }
    }

    pub fn render<V: 'static>(
        &self,
        theme: &Theme,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, CommandPaletteAction, &mut Context<V>) + 'static + Copy,
    ) -> Stateful<Div> {
        let mut dialog = div()
            .id("command-palette-dialog")
            .w(px(580.))
            .flex()
            .flex_col()
            .rounded_xl()
            .border_1()
            .border_color(rgb(theme.border))
            .bg(rgb(theme.surface))
            .shadow_lg();

        // Search Input Header
        let search_header = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px_4()
            .py_3()
            .border_b_1()
            .border_color(rgb(theme.border))
            .child(
                div()
                    .text_base()
                    .text_color(rgb(theme.muted))
                    .child("⌕"),
            )
            .child(
                div()
                    .flex_1()
                    .text_base()
                    .text_color(if self.query.is_empty() {
                        rgb(theme.faint)
                    } else {
                        rgb(theme.text)
                    })
                    .child(if self.query.is_empty() {
                        "Type a command, container, or search destination…".to_string()
                    } else {
                        self.query.clone()
                    }),
            )
            .child(
                div()
                    .id("cp-esc-btn")
                    .px(px(6.))
                    .py(px(2.))
                    .rounded_md()
                    .bg(rgb(theme.surface_hover))
                    .hover(|s| s.bg(rgb(theme.border)))
                    .cursor_pointer()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(theme.muted))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        on_action(view, CommandPaletteAction::Close, cx);
                    }))
                    .child("ESC"),
            );

        dialog = dialog.child(search_header);

        // Results list
        let mut list = div()
            .id("command-palette-results")
            .flex()
            .flex_col()
            .p_2()
            .gap(px(2.))
            .flex_1();

        if self.results.is_empty() {
            list = list.child(
                div()
                    .p_6()
                    .text_center()
                    .text_sm()
                    .text_color(rgb(theme.muted))
                    .child("No matching commands or resources found."),
            );
        } else {
            // Scroll indicator above
            if self.scroll_offset > 0 {
                list = list.child(
                    div()
                        .px_3()
                        .py(px(2.))
                        .text_xs()
                        .text_center()
                        .text_color(rgb(theme.faint))
                        .child(format!("▲ {} more above", self.scroll_offset)),
                );
            }

            let visible_items = self
                .results
                .iter()
                .enumerate()
                .skip(self.scroll_offset)
                .take(Self::WINDOW_SIZE);

            for (idx, item) in visible_items {
                let is_selected = idx == self.selected_index;
                let category_color = match item.category {
                    SearchCategory::Navigation => theme.accent,
                    SearchCategory::Container => theme.ok,
                    SearchCategory::Action => theme.warn,
                    SearchCategory::Setting => theme.muted,
                };

                let item_id = item.id.clone();
                let category = item.category;

                let row = div()
                    .id(ElementId::Name(SharedString::from(format!("cp-item-{}", item.id))))
                    .flex()
                    .justify_between()
                    .items_center()
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .cursor_pointer()
                    .when(is_selected, |d| {
                        d.bg(rgb(theme.surface_hover))
                            .border_1()
                            .border_color(Theme::tint(theme.accent, 0x66))
                    })
                    .hover(|d| d.bg(rgb(theme.surface_hover)))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        let action = match category {
                            SearchCategory::Navigation => {
                                CommandPaletteAction::Navigate(item_id.clone())
                            }
                            SearchCategory::Action => {
                                CommandPaletteAction::ExecuteQuickAction(item_id.clone())
                            }
                            SearchCategory::Container => {
                                CommandPaletteAction::SelectContainer(item_id.clone())
                            }
                            SearchCategory::Setting => {
                                CommandPaletteAction::Navigate("nav:settings".to_string())
                            }
                        };
                        on_action(view, action, cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .min_w(px(0.))
                            .flex_1()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(
                                        div()
                                            .px(px(5.))
                                            .py(px(1.))
                                            .rounded_md()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .border_1()
                                            .border_color(Theme::tint(category_color, 0x44))
                                            .bg(Theme::tint(category_color, 0x18))
                                            .text_color(rgb(category_color))
                                            .child(item.category.label().to_uppercase()),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(theme.text))
                                            .truncate()
                                            .child(item.title.clone()),
                                    ),
                            )
                            .children(item.subtitle.as_ref().map(|sub| {
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.faint))
                                    .truncate()
                                    .child(sub.clone())
                            })),
                    );

                let right_col = div().flex().items_center().gap_2();
                let right_col = if let Some(shortcut) = &item.shortcut {
                    right_col.child(
                        div()
                            .px(px(6.))
                            .py(px(2.))
                            .rounded_md()
                            .bg(rgb(theme.surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.muted))
                            .child(shortcut.clone()),
                    )
                } else {
                    right_col
                };

                list = list.child(row.child(right_col));
            }

            // Scroll indicator below
            let remaining = self
                .results
                .len()
                .saturating_sub(self.scroll_offset + Self::WINDOW_SIZE);
            if remaining > 0 {
                list = list.child(
                    div()
                        .px_3()
                        .py(px(2.))
                        .text_xs()
                        .text_center()
                        .text_color(rgb(theme.faint))
                        .child(format!("▼ {} more below", remaining)),
                );
            }
        }

        dialog = dialog.child(list);

        // Footer instructions
        let current_pos = if self.results.is_empty() {
            0
        } else {
            self.selected_index + 1
        };
        let footer = div()
            .flex()
            .justify_between()
            .items_center()
            .px_4()
            .py_2()
            .border_t_1()
            .border_color(rgb(theme.border))
            .bg(rgb(theme.sidebar))
            .text_xs()
            .text_color(rgb(theme.muted))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child("↑↓ to navigate")
                    .child("↵ to select")
                    .child("esc to dismiss"),
            )
            .child(format!("{current_pos} of {} items", self.results.len()));

        dialog = dialog.child(footer);

        // Backdrop wrapper
        div()
            .id("command-palette-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(Theme::tint(theme.bg, 0xd0))
            .on_click(cx.listener(move |view, _, _, cx| {
                on_action(view, CommandPaletteAction::Close, cx);
            }))
            .child(dialog)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selecting_down_scrolls_past_machines_to_terminal() {
        let mut palette = CommandPalette::new(&[]);
        assert_eq!(palette.selected_index, 0);
        assert_eq!(palette.scroll_offset, 0);

        // Advance 6 times to reach Terminal (index 6)
        for _ in 0..6 {
            palette.select_next();
        }
        assert_eq!(palette.selected_index, 6);
        assert_eq!(palette.selected_item().unwrap().title, "Terminal");

        // Advance to Logs (index 7) -> scroll_offset slides down to 1
        palette.select_next();
        assert_eq!(palette.selected_index, 7);
        assert_eq!(palette.selected_item().unwrap().title, "Logs");
        assert_eq!(palette.scroll_offset, 1);

        // Move back up to Terminal -> scroll_offset stays visible
        palette.select_prev();
        assert_eq!(palette.selected_index, 6);
        assert_eq!(palette.selected_item().unwrap().title, "Terminal");
    }
}
