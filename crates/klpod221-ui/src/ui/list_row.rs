// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use gpui::prelude::FluentBuilder;
use gpui::{
    div, AnyElement, App, ElementId, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Pixels, Point, Styled, Window,
};
use std::sync::Arc;

type ClickHandler = Arc<dyn Fn(&mut Window, &mut App) + 'static>;
type MousePointHandler = Arc<dyn Fn(Point<Pixels>, &mut Window, &mut App) + 'static>;

/// Hoverable, optionally selectable list row with leading and trailing slots.
#[derive(IntoElement)]
pub struct ListRow {
    id: ElementId,
    selected: bool,
    compact: bool,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    on_click: Option<ClickHandler>,
    on_double_click: Option<ClickHandler>,
    on_right_click: Option<MousePointHandler>,
}

impl ListRow {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            selected: false,
            compact: false,
            leading: None,
            trailing: None,
            on_click: None,
            on_double_click: None,
            on_right_click: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Arc::new(handler));
        self
    }

    pub fn on_double_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_double_click = Some(Arc::new(handler));
        self
    }

    pub fn on_right_click(
        mut self,
        handler: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_right_click = Some(Arc::new(handler));
        self
    }
}

impl gpui::RenderOnce for ListRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let is_interactive = self.on_click.is_some() || self.on_double_click.is_some();

        let mut row = div()
            .id(self.id)
            .w_full()
            .min_w_0()
            .px_3()
            .rounded_md()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .bg(if self.selected {
                c.surface_hover
            } else {
                c.bg_secondary
            })
            .border_1()
            .border_color(if self.selected {
                c.accent_border
            } else {
                c.border_subtle
            })
            .when(self.compact, |el| el.py_1p5())
            .when(!self.compact, |el| el.py_2())
            .when(is_interactive, |el| {
                let surface_hover = c.surface_hover;
                let border_strong = c.border_strong;
                el.cursor_pointer()
                    .hover(move |s| s.bg(surface_hover).border_color(border_strong))
            })
            .when_some(self.leading, |el, leading| {
                el.child(div().flex_1().min_w_0().flex().items_center().gap_2().child(leading))
            })
            .when_some(self.trailing, |el, trailing| {
                el.child(div().flex_shrink_0().flex().items_center().gap_1p5().child(trailing))
            });

        if self.on_click.is_some() || self.on_double_click.is_some() {
            let on_click = self.on_click;
            let on_double = self.on_double_click;
            row = row.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                if ev.click_count >= 2 {
                    if let Some(dbl) = &on_double {
                        dbl(window, cx);
                    } else if let Some(cb) = &on_click {
                        cb(window, cx);
                    }
                } else if let Some(cb) = &on_click {
                    cb(window, cx);
                }
            });
        }

        if let Some(rc) = self.on_right_click {
            row = row.on_mouse_down(MouseButton::Right, move |ev, window, cx| {
                rc(ev.position, window, cx);
                cx.stop_propagation();
            });
        }

        row
    }
}
