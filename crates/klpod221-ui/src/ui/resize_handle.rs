// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, App, ElementId, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Styled, Window,
};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeAxis {
    /// Horizontal bar dividing top/bottom panels (`row-resize` cursor).
    Horizontal,
    /// Vertical bar dividing left/right panels (`col-resize` cursor).
    Vertical,
}

type MouseDownHandler = Arc<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>;

/// Reusable 5px resize hit target with a centered 1px themed hairline and hover/active highlight.
#[derive(IntoElement)]
pub struct ResizeHandle {
    id: ElementId,
    axis: ResizeAxis,
    active: bool,
    on_mouse_down: Option<MouseDownHandler>,
}

impl ResizeHandle {
    pub fn horizontal(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: ResizeAxis::Horizontal,
            active: false,
            on_mouse_down: None,
        }
    }

    pub fn vertical(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: ResizeAxis::Vertical,
            active: false,
            on_mouse_down: None,
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_mouse_down(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_down = Some(Arc::new(handler));
        self
    }
}

impl gpui::RenderOnce for ResizeHandle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let accent_bg = c.accent_bg;

        let mut handle = div()
            .id(self.id)
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .hover(move |s| s.bg(accent_bg))
            .when(self.active, |el| el.bg(accent_bg));

        handle = match self.axis {
            ResizeAxis::Horizontal => handle
                .h(px(5.0))
                .w_full()
                .cursor_row_resize()
                .child(div().w_full().h(px(1.0)).bg(c.border_subtle)),
            ResizeAxis::Vertical => handle
                .w(px(5.0))
                .h_full()
                .cursor_col_resize()
                .child(div().h_full().w(px(1.0)).bg(c.border_subtle)),
        };

        if let Some(cb) = self.on_mouse_down {
            handle = handle.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                cb(event, window, cx);
                cx.stop_propagation();
            });
        }

        handle
    }
}
