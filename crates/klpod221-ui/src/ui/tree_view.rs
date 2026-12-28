// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use crate::ui::icon::icon;
use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, App, ElementId, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, Point, Rgba, Styled, Window,
};
use std::sync::Arc;

type ClickHandler = Arc<dyn Fn(&mut Window, &mut App) + 'static>;
type MousePointHandler = Arc<dyn Fn(Point<Pixels>, &mut Window, &mut App) + 'static>;

/// Hierarchical explorer row for schema browsers, folders, and mail trees.
#[derive(IntoElement)]
pub struct TreeNode {
    id: ElementId,
    label: String,
    depth: usize,
    icon_name: Option<&'static str>,
    icon_color: Option<Rgba>,
    expandable: bool,
    expanded: bool,
    selected: bool,
    badge: Option<String>,
    on_toggle: Option<ClickHandler>,
    on_click: Option<ClickHandler>,
    on_double_click: Option<ClickHandler>,
    on_right_click: Option<MousePointHandler>,
}

impl TreeNode {
    pub fn new(id: impl Into<ElementId>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            depth: 0,
            icon_name: None,
            icon_color: None,
            expandable: false,
            expanded: false,
            selected: false,
            badge: None,
            on_toggle: None,
            on_click: None,
            on_double_click: None,
            on_right_click: None,
        }
    }

    pub fn depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }

    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon_name = Some(name);
        self
    }

    pub fn icon_color(mut self, color: Rgba) -> Self {
        self.icon_color = Some(color);
        self
    }

    pub fn expandable(mut self, expandable: bool) -> Self {
        self.expandable = expandable;
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn badge(mut self, text: impl Into<String>) -> Self {
        self.badge = Some(text.into());
        self
    }

    pub fn on_toggle(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Arc::new(handler));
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

impl gpui::RenderOnce for TreeNode {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let hover_bg = c.surface_hover;
        let pad_left = px(8.0 + (self.depth as f32) * 14.0);
        let icon_col = self
            .icon_color
            .unwrap_or(if self.selected { c.accent } else { c.text_muted });

        let chevron = if self.expandable {
            let on_toggle = self.on_toggle;
            let mut chev = div()
                .w(px(14.0))
                .h(px(14.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded_sm()
                .cursor_pointer()
                .child(icon(
                    if self.expanded {
                        "chevron-down"
                    } else {
                        "chevron-right"
                    },
                    12.0,
                    c.text_muted,
                ));
            if let Some(toggle) = on_toggle {
                chev = chev.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    toggle(window, cx);
                    cx.stop_propagation();
                });
            }
            chev.into_any_element()
        } else {
            div().w(px(14.0)).flex_shrink_0().into_any_element()
        };

        let mut row = div()
            .id(self.id)
            .w_full()
            .h(px(26.0))
            .pl(pad_left)
            .pr_2()
            .rounded_md()
            .flex()
            .items_center()
            .gap_1p5()
            .cursor_pointer()
            .bg(if self.selected {
                c.accent_bg
            } else {
                gpui::Rgba::from(gpui::transparent_black())
            })
            .hover(move |s| s.bg(hover_bg))
            .child(chevron)
            .when_some(self.icon_name, |el, name| {
                el.child(icon(name, 13.0, icon_col))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .font_weight(if self.selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if self.selected {
                        c.text_primary
                    } else {
                        c.text_secondary
                    })
                    .child(self.label),
            )
            .when_some(self.badge, |el, text| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .px_1p5()
                        .rounded_sm()
                        .bg(c.bg_tertiary)
                        .text_xs()
                        .text_color(c.text_dim)
                        .child(text),
                )
            });

        if self.on_click.is_some() || self.on_double_click.is_some() {
            let on_click = self.on_click;
            let on_dbl = self.on_double_click;
            row = row.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                if ev.click_count >= 2 {
                    if let Some(dbl) = &on_dbl {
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
