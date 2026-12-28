// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use crate::ui::icon::icon;
use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, AnyElement, App, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Rgba, Styled, Window,
};
use std::sync::Arc;

type ClickHandler = Arc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Individual item displayed inside [`StatusBar`].
#[derive(IntoElement)]
pub struct StatusBarItem {
    id: Option<ElementId>,
    label: String,
    icon_name: Option<&'static str>,
    dot: Option<Rgba>,
    accent: bool,
    on_click: Option<ClickHandler>,
}

impl StatusBarItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            id: None,
            label: label.into(),
            icon_name: None,
            dot: None,
            accent: false,
            on_click: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon_name = Some(name);
        self
    }

    pub fn dot(mut self, color: Rgba) -> Self {
        self.dot = Some(color);
        self
    }

    pub fn accent(mut self) -> Self {
        self.accent = true;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Arc::new(handler));
        self
    }
}

impl gpui::RenderOnce for StatusBarItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let hover_bg = c.surface_hover;
        let fg = if self.accent { c.accent } else { c.text_muted };

        let content = div()
            .h_full()
            .px_2()
            .flex()
            .items_center()
            .gap_1p5()
            .text_xs()
            .text_color(fg)
            .when_some(self.dot, |el, color| {
                el.child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(color))
            })
            .when_some(self.icon_name, |el, name| el.child(icon(name, 11.0, fg)))
            .child(self.label);

        if let Some(cb) = self.on_click {
            let el_id = self
                .id
                .unwrap_or_else(|| ElementId::Name("status-bar-item".into()));
            content
                .id(el_id)
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cb(window, cx);
                    cx.stop_propagation();
                })
                .into_any_element()
        } else {
            content.into_any_element()
        }
    }
}

/// Compact 24px bottom status bar shared across desktop apps.
#[derive(IntoElement)]
pub struct StatusBar {
    left: Vec<AnyElement>,
    right: Vec<AnyElement>,
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            left: Vec::new(),
            right: Vec::new(),
        }
    }

    pub fn left(mut self, item: impl IntoElement) -> Self {
        self.left.push(item.into_any_element());
        self
    }

    pub fn right(mut self, item: impl IntoElement) -> Self {
        self.right.push(item.into_any_element());
        self
    }
}

impl gpui::RenderOnce for StatusBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        div()
            .h(px(24.0))
            .min_h(px(24.0))
            .w_full()
            .px_1()
            .bg(c.bg_secondary)
            .border_t_1()
            .border_color(c.border_subtle)
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(div().flex().items_center().h_full().children(self.left))
            .child(div().flex().items_center().h_full().children(self.right))
    }
}
