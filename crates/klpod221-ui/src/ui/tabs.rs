// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use crate::ui::icon::icon;
use crate::ui::size::ControlSize;
use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, AnyElement, App, ElementId, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, Point, Rgba, Styled, Window,
};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabVariant {
    Underline,
    Pill,
    Vertical,
}

type ClickHandler = Arc<dyn Fn(&mut Window, &mut App) + 'static>;
type MousePointHandler = Arc<dyn Fn(Point<Pixels>, &mut Window, &mut App) + 'static>;

/// A single tab or sidebar navigation item for [`Tabs`].
pub struct TabItem {
    id: ElementId,
    label: String,
    icon_name: Option<&'static str>,
    badge: Option<String>,
    dot: Option<Rgba>,
    active: bool,
    on_click: Option<ClickHandler>,
    on_right_click: Option<MousePointHandler>,
    on_middle_click: Option<ClickHandler>,
}

impl TabItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon_name: None,
            badge: None,
            dot: None,
            active: false,
            on_click: None,
            on_right_click: None,
            on_middle_click: None,
        }
    }

    pub fn icon(mut self, icon_name: &'static str) -> Self {
        self.icon_name = Some(icon_name);
        self
    }

    pub fn badge(mut self, text: impl Into<String>) -> Self {
        self.badge = Some(text.into());
        self
    }

    pub fn dot(mut self, color: Rgba) -> Self {
        self.dot = Some(color);
        self
    }

    pub fn dot_success(mut self, show: bool) -> Self {
        self.dot = show.then(|| gpui::rgb(0x34d399));
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Arc::new(handler));
        self
    }

    pub fn on_right_click(
        mut self,
        handler: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_right_click = Some(Arc::new(handler));
        self
    }

    pub fn on_middle_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_middle_click = Some(Arc::new(handler));
        self
    }
}

enum TabEntry {
    Item(TabItem),
    Divider,
}

/// Reusable stateless `RenderOnce` tab bar and vertical sidebar navigation control.
#[derive(IntoElement)]
pub struct Tabs {
    variant: TabVariant,
    size: ControlSize,
    entries: Vec<TabEntry>,
    trailing: Option<AnyElement>,
    width: Option<Pixels>,
}

impl Default for Tabs {
    fn default() -> Self {
        Self::new()
    }
}

impl Tabs {
    pub fn new() -> Self {
        Self {
            variant: TabVariant::Pill,
            size: ControlSize::Sm,
            entries: Vec::new(),
            trailing: None,
            width: None,
        }
    }

    pub fn underline() -> Self {
        Self::new().variant(TabVariant::Underline)
    }

    pub fn pill() -> Self {
        Self::new().variant(TabVariant::Pill)
    }

    pub fn vertical() -> Self {
        Self::new().variant(TabVariant::Vertical)
    }

    pub fn variant(mut self, variant: TabVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn item(mut self, item: TabItem) -> Self {
        self.entries.push(TabEntry::Item(item));
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = TabItem>) -> Self {
        for item in items {
            self.entries.push(TabEntry::Item(item));
        }
        self
    }

    pub fn divider(mut self) -> Self {
        self.entries.push(TabEntry::Divider);
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }
}

impl gpui::RenderOnce for Tabs {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::active(cx);
        let c = &theme.colors;
        let transparent = gpui::rgba(0x00000000);

        let (px_val, py_val, font_size, icon_size): (f32, f32, f32, f32) = match self.size {
            ControlSize::Xs => (8.0, 3.0, 11.0, 12.0),
            ControlSize::Sm => (10.0, 5.0, 12.0, 13.0),
            ControlSize::Md => (12.0, 6.0, 12.5, 14.0),
            ControlSize::Lg => (14.0, 8.0, 13.5, 15.0),
            ControlSize::Xl => (16.0, 10.0, 14.5, 16.0),
        };

        let render_badge = |text: String, active: bool| {
            div()
                .px(px(6.0))
                .py(px(1.0))
                .rounded_full()
                .bg(if active { c.accent_bg } else { c.bg_tertiary })
                .text_size(px(10.0))
                .line_height(px(12.0))
                .text_color(if active { c.accent } else { c.text_muted })
                .child(text)
        };

        match self.variant {
            TabVariant::Vertical => {
                let mut container = div().flex().flex_col().gap_1();
                container = if let Some(w) = self.width {
                    container.w(w).flex_shrink_0()
                } else {
                    container.w_full()
                };

                for entry in self.entries {
                    match entry {
                        TabEntry::Divider => {
                            container = container.child(
                                div().my_1().h(px(1.0)).w_full().bg(c.border_subtle),
                            );
                        }
                        TabEntry::Item(item) => {
                            let active = item.active;
                            let ghost_hover = c.ghost_hover;
                            let on_click = item.on_click;
                            let mut row = div()
                                .id(item.id)
                                .px_3()
                                .py(px(py_val.max(6.0)))
                                .rounded_lg()
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .bg(if active { c.accent_bg } else { transparent })
                                .border_1()
                                .border_color(if active { c.accent_border } else { transparent })
                                .hover(move |s| if active { s } else { s.bg(ghost_hover) })
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2p5()
                                        .when_some(item.icon_name, |el, name| {
                                            el.child(icon(
                                                name,
                                                icon_size,
                                                if active { c.accent } else { c.text_muted },
                                            ))
                                        })
                                        .child(
                                            div()
                                                .text_size(px(font_size))
                                                .font_weight(if active {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(if active {
                                                    c.text_primary
                                                } else {
                                                    c.text_secondary
                                                })
                                                .child(item.label),
                                        ),
                                );

                            if item.badge.is_some() || item.dot.is_some() {
                                row = row.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .when_some(item.badge, |el, b| {
                                            el.child(render_badge(b, active))
                                        })
                                        .when_some(item.dot, |el, color| {
                                            el.child(
                                                div()
                                                    .w(px(6.0))
                                                    .h(px(6.0))
                                                    .rounded_full()
                                                    .bg(color),
                                            )
                                        }),
                                );
                            }

                            if let Some(cb) = on_click {
                                row = row.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cb(window, cx);
                                    cx.stop_propagation();
                                });
                            }
                            if let Some(rc) = item.on_right_click {
                                row = row.on_mouse_down(
                                    MouseButton::Right,
                                    move |ev, window, cx| {
                                        rc(ev.position, window, cx);
                                        cx.stop_propagation();
                                    },
                                );
                            }
                            if let Some(mc) = item.on_middle_click {
                                row = row.on_mouse_down(
                                    MouseButton::Middle,
                                    move |_, window, cx| {
                                        mc(window, cx);
                                        cx.stop_propagation();
                                    },
                                );
                            }
                            container = container.child(row);
                        }
                    }
                }

                if let Some(trailing) = self.trailing {
                    container = container.child(trailing);
                }
                container.into_any_element()
            }

            TabVariant::Pill => {
                let mut list = div().flex().items_center().gap_1p5();
                let text_primary = c.text_primary;

                for entry in self.entries {
                    match entry {
                        TabEntry::Divider => {
                            list = list.child(div().mx_1().w(px(1.0)).h(px(16.0)).bg(c.border_subtle));
                        }
                        TabEntry::Item(item) => {
                            let active = item.active;
                            let on_click = item.on_click;
                            let mut btn = div()
                                .id(item.id)
                                .px(px(px_val))
                                .py(px(py_val))
                                .rounded_lg()
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .text_size(px(font_size))
                                .line_height(px(font_size))
                                .font_weight(if active {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .bg(if active { c.bg_secondary } else { transparent })
                                .text_color(if active { c.text_primary } else { c.text_muted })
                                .border_1()
                                .border_color(if active { c.border_strong } else { transparent })
                                .hover(move |s| s.text_color(text_primary))
                                .when_some(item.icon_name, |el, name| {
                                    el.child(icon(
                                        name,
                                        icon_size,
                                        if active { c.accent } else { c.text_muted },
                                    ))
                                })
                                .child(item.label)
                                .when_some(item.badge, |el, b| el.child(render_badge(b, active)))
                                .when_some(item.dot, |el, color| {
                                    el.child(
                                        div().w(px(6.0)).h(px(6.0)).rounded_full().bg(color),
                                    )
                                });

                            if let Some(cb) = on_click {
                                btn = btn.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cb(window, cx);
                                    cx.stop_propagation();
                                });
                            }
                            if let Some(rc) = item.on_right_click {
                                btn = btn.on_mouse_down(
                                    MouseButton::Right,
                                    move |ev, window, cx| {
                                        rc(ev.position, window, cx);
                                        cx.stop_propagation();
                                    },
                                );
                            }
                            if let Some(mc) = item.on_middle_click {
                                btn = btn.on_mouse_down(
                                    MouseButton::Middle,
                                    move |_, window, cx| {
                                        mc(window, cx);
                                        cx.stop_propagation();
                                    },
                                );
                            }
                            list = list.child(btn);
                        }
                    }
                }

                let mut bar = div().w_full().flex().items_center().justify_between().gap_2();
                bar = bar.child(list);
                if let Some(trailing) = self.trailing {
                    bar = bar.child(trailing);
                }
                bar.into_any_element()
            }

            TabVariant::Underline => {
                let mut list = div().flex().items_center().gap_2();
                let text_primary = c.text_primary;

                for entry in self.entries {
                    match entry {
                        TabEntry::Divider => {
                            list = list.child(div().mx_1().w(px(1.0)).h(px(16.0)).bg(c.border_subtle));
                        }
                        TabEntry::Item(item) => {
                            let active = item.active;
                            let on_click = item.on_click;
                            let mut btn = div()
                                .id(item.id)
                                .px(px(px_val))
                                .py(px(py_val + 1.0))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .text_size(px(font_size))
                                .line_height(px(font_size))
                                .font_weight(if active {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(if active { c.text_primary } else { c.text_muted })
                                .border_b_2()
                                .border_color(if active { c.accent } else { transparent })
                                .hover(move |s| s.text_color(text_primary))
                                .when_some(item.icon_name, |el, name| {
                                    el.child(icon(
                                        name,
                                        icon_size,
                                        if active { c.accent } else { c.text_muted },
                                    ))
                                })
                                .child(item.label)
                                .when_some(item.badge, |el, b| el.child(render_badge(b, active)))
                                .when_some(item.dot, |el, color| {
                                    el.child(
                                        div().w(px(6.0)).h(px(6.0)).rounded_full().bg(color),
                                    )
                                });

                            if let Some(cb) = on_click {
                                btn = btn.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cb(window, cx);
                                    cx.stop_propagation();
                                });
                            }
                            if let Some(rc) = item.on_right_click {
                                btn = btn.on_mouse_down(
                                    MouseButton::Right,
                                    move |ev, window, cx| {
                                        rc(ev.position, window, cx);
                                        cx.stop_propagation();
                                    },
                                );
                            }
                            if let Some(mc) = item.on_middle_click {
                                btn = btn.on_mouse_down(
                                    MouseButton::Middle,
                                    move |_, window, cx| {
                                        mc(window, cx);
                                        cx.stop_propagation();
                                    },
                                );
                            }
                            list = list.child(btn);
                        }
                    }
                }

                let mut bar = div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .border_b_1()
                    .border_color(c.border_subtle);
                bar = bar.child(list);
                if let Some(trailing) = self.trailing {
                    bar = bar.child(div().pb_1().child(trailing));
                }
                bar.into_any_element()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_builder_supports_items_dividers_and_flags() {
        let item = TabItem::new("tab-1", "General")
            .icon("settings")
            .badge("2")
            .dot_success(true)
            .active(true);
        assert!(item.active);
        assert_eq!(item.icon_name, Some("settings"));
        assert_eq!(item.badge.as_deref(), Some("2"));
        assert!(item.dot.is_some());

        let tabs = Tabs::vertical()
            .size(ControlSize::Md)
            .item(item)
            .divider()
            .item(TabItem::new("tab-2", "About"));
        assert_eq!(tabs.variant, TabVariant::Vertical);
        assert_eq!(tabs.size, ControlSize::Md);
        assert_eq!(tabs.entries.len(), 3);
    }
}
