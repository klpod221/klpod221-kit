// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use crate::ui::icon::icon;
use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, App, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    Styled, Window,
};
use std::sync::Arc;

type PageChangeHandler = Arc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Computes the 1-based `(start, end)` range of visible items for a page.
pub fn page_item_range(page: usize, page_size: usize, total_items: usize) -> (usize, usize) {
    if total_items == 0 || page_size == 0 {
        return (0, 0);
    }
    let p = page.max(1);
    let start = (p - 1).saturating_mul(page_size) + 1;
    if start > total_items {
        return (total_items, total_items);
    }
    let end = start.saturating_add(page_size - 1).min(total_items);
    (start, end)
}

/// Compact 1-based pagination control for tables, logs, and message lists.
#[derive(IntoElement)]
pub struct Pagination {
    id: SharedString,
    page: usize,
    total_pages: usize,
    total_items: Option<usize>,
    page_size: Option<usize>,
    on_page_change: Option<PageChangeHandler>,
}

impl Pagination {
    pub fn new(id: impl Into<SharedString>, page: usize, total_pages: usize) -> Self {
        let total = total_pages.max(1);
        Self {
            id: id.into(),
            page: page.clamp(1, total),
            total_pages: total,
            total_items: None,
            page_size: None,
            on_page_change: None,
        }
    }

    pub fn total_items(mut self, total: usize) -> Self {
        self.total_items = Some(total);
        self
    }

    pub fn page_size(mut self, size: usize) -> Self {
        self.page_size = Some(size);
        self
    }

    pub fn on_page_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_page_change = Some(Arc::new(handler));
        self
    }
}

impl gpui::RenderOnce for Pagination {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let hover_bg = c.surface_hover;
        let can_prev = self.page > 1;
        let can_next = self.page < self.total_pages;
        let prev_page = self.page.saturating_sub(1).max(1);
        let next_page = (self.page + 1).min(self.total_pages);
        let on_prev = self.on_page_change.clone();
        let on_next = self.on_page_change;

        let range_label = match (self.total_items, self.page_size) {
            (Some(total), Some(ps)) => {
                let (s, e) = page_item_range(self.page, ps, total);
                Some(format!("Showing {s}–{e} of {total}"))
            }
            _ => None,
        };

        let mut prev_btn = div()
            .id(SharedString::from(format!("{}-prev", self.id)))
            .h(px(24.0))
            .px_2()
            .rounded_sm()
            .border_1()
            .border_color(c.border_subtle)
            .bg(c.bg_secondary)
            .flex()
            .items_center()
            .gap_1()
            .text_xs()
            .text_color(if can_prev { c.text_secondary } else { c.text_dim })
            .when(can_prev, |el| el.cursor_pointer().hover(move |s| s.bg(hover_bg)))
            .child(icon(
                "chevron-left",
                12.0,
                if can_prev { c.text_muted } else { c.text_dim },
            ))
            .child("Prev");
        if can_prev {
            if let Some(cb) = on_prev {
                prev_btn = prev_btn.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cb(prev_page, window, cx);
                    cx.stop_propagation();
                });
            }
        }

        let mut next_btn = div()
            .id(SharedString::from(format!("{}-next", self.id)))
            .h(px(24.0))
            .px_2()
            .rounded_sm()
            .border_1()
            .border_color(c.border_subtle)
            .bg(c.bg_secondary)
            .flex()
            .items_center()
            .gap_1()
            .text_xs()
            .text_color(if can_next { c.text_secondary } else { c.text_dim })
            .when(can_next, |el| el.cursor_pointer().hover(move |s| s.bg(hover_bg)))
            .child("Next")
            .child(icon(
                "chevron-right",
                12.0,
                if can_next { c.text_muted } else { c.text_dim },
            ));
        if can_next {
            if let Some(cb) = on_next {
                next_btn = next_btn.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cb(next_page, window, cx);
                    cx.stop_propagation();
                });
            }
        }

        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .text_color(c.text_muted)
                    .when_some(range_label, |el, lbl| el.child(lbl)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(prev_btn)
                    .child(
                        div()
                            .text_xs()
                            .text_color(c.text_secondary)
                            .child(format!("Page {} / {}", self.page, self.total_pages)),
                    )
                    .child(next_btn),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_page_item_ranges() {
        assert_eq!(page_item_range(1, 25, 0), (0, 0));
        assert_eq!(page_item_range(1, 25, 100), (1, 25));
        assert_eq!(page_item_range(2, 25, 100), (26, 50));
        assert_eq!(page_item_range(4, 25, 90), (76, 90));
    }
}
