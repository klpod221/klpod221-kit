// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

//! Shared form & list UI primitives eliminating per-modal boilerplate.

use crate::theme::Theme;
use crate::ui::icon::icon;
use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, AnyElement, App, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, SharedString, Styled, Window,
};
use std::sync::Arc;

type VoidHandler = Arc<dyn Fn(&mut Window, &mut App) + 'static>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    Error,
    Warning,
    Info,
}

#[derive(IntoElement)]
struct FieldLabel(&'static str);

impl gpui::RenderOnce for FieldLabel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        div()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(c.text_secondary)
            .child(self.0)
    }
}

pub fn field_label(text: &'static str) -> impl IntoElement {
    FieldLabel(text)
}

pub fn form_field(label: &'static str, input: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(field_label(label))
        .child(input)
}

#[derive(IntoElement)]
struct Chip {
    id: SharedString,
    text: String,
    selected: bool,
    on_click: VoidHandler,
}

impl gpui::RenderOnce for Chip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let accent_border = c.accent_border;
        let on_click = self.on_click;
        div()
            .id(self.id)
            .px_2p5()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .bg(if self.selected {
                c.accent_bg
            } else {
                c.bg_secondary
            })
            .border_1()
            .border_color(if self.selected {
                c.accent_border
            } else {
                c.border_strong
            })
            .hover(move |s| s.border_color(accent_border))
            .text_xs()
            .text_color(if self.selected {
                c.text_primary
            } else {
                c.text_muted
            })
            .child(self.text)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                on_click(window, cx);
                cx.stop_propagation();
            })
    }
}

pub fn chip(
    id: impl Into<SharedString>,
    text: impl Into<String>,
    selected: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    Chip {
        id: id.into(),
        text: text.into(),
        selected,
        on_click: Arc::new(on_click),
    }
}

#[derive(IntoElement)]
struct Checkbox {
    id: SharedString,
    label: String,
    checked: bool,
    on_toggle: VoidHandler,
}

impl gpui::RenderOnce for Checkbox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let accent_border = c.accent_border;
        let on_toggle = self.on_toggle;
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                on_toggle(window, cx);
                cx.stop_propagation();
            })
            .child(
                div()
                    .w(px(16.0))
                    .h(px(16.0))
                    .rounded_sm()
                    .border_1()
                    .border_color(if self.checked {
                        c.accent_border
                    } else {
                        c.border_input
                    })
                    .hover(move |s| s.border_color(accent_border))
                    .bg(if self.checked {
                        c.accent_bg
                    } else {
                        c.bg_input
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(self.checked, |el| el.child(icon("check", 11.0, c.accent))),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(c.text_secondary)
                    .child(self.label),
            )
    }
}

pub fn checkbox(
    id: impl Into<SharedString>,
    label: impl Into<String>,
    checked: bool,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    Checkbox {
        id: id.into(),
        label: label.into(),
        checked,
        on_toggle: Arc::new(on_toggle),
    }
}

#[derive(IntoElement)]
struct ToggleSwitch {
    id: SharedString,
    checked: bool,
    on_toggle: VoidHandler,
}

impl gpui::RenderOnce for ToggleSwitch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let on_toggle = self.on_toggle;
        div()
            .id(self.id)
            .flex_shrink_0()
            .w(px(36.0))
            .h(px(20.0))
            .p(px(2.0))
            .rounded_full()
            .cursor_pointer()
            .flex()
            .items_center()
            .bg(if self.checked {
                c.accent
            } else {
                c.border_strong
            })
            .when(self.checked, |el| el.justify_end())
            .when(!self.checked, |el| el.justify_start())
            .child(
                div()
                    .w(px(16.0))
                    .h(px(16.0))
                    .rounded_full()
                    .bg(gpui::rgb(0xffffff)),
            )
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                on_toggle(window, cx);
                cx.stop_propagation();
            })
    }
}

/// Pill-style on/off toggle switch.
pub fn toggle_switch(
    id: impl Into<SharedString>,
    checked: bool,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    ToggleSwitch {
        id: id.into(),
        checked,
        on_toggle: Arc::new(on_toggle),
    }
}

#[derive(IntoElement)]
struct AlertBox {
    kind: AlertKind,
    text: String,
}

impl gpui::RenderOnce for AlertBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::active(cx);
        let c = theme.colors;
        let (bg, border, icon_name, icon_col, text_col) = match self.kind {
            AlertKind::Error => (
                c.btn_danger_bg,
                c.btn_danger_border,
                "triangle-alert",
                c.btn_danger_text,
                c.btn_danger_text,
            ),
            AlertKind::Warning => {
                if theme.is_light {
                    (
                        gpui::rgba(0xf59e0b1f),
                        gpui::rgba(0xd9770666),
                        "triangle-alert",
                        gpui::rgb(0xb45309),
                        gpui::rgb(0xb45309),
                    )
                } else {
                    (
                        gpui::rgba(0xf59e0b22),
                        gpui::rgba(0xf59e0b44),
                        "triangle-alert",
                        gpui::rgb(0xfbbf24),
                        gpui::rgb(0xfbbf24),
                    )
                }
            }
            AlertKind::Info => (c.accent_bg, c.accent_border, "info", c.accent, c.text_primary),
        };

        div()
            .p_3()
            .rounded_lg()
            .bg(bg)
            .border_1()
            .border_color(border)
            .flex()
            .items_start()
            .gap_2p5()
            .child(icon(icon_name, 15.0, icon_col))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_xs()
                    .text_color(text_col)
                    .child(self.text),
            )
    }
}

pub fn alert_box(kind: AlertKind, text: impl Into<String>) -> impl IntoElement {
    AlertBox {
        kind,
        text: text.into(),
    }
}

#[derive(IntoElement)]
struct EmptyState {
    icon_name: &'static str,
    title: String,
    subtitle: String,
    action: Option<AnyElement>,
}

impl gpui::RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        div()
            .p_8()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2p5()
            .child(
                div()
                    .p_3()
                    .rounded_full()
                    .bg(c.bg_tertiary)
                    .child(icon(self.icon_name, 24.0, c.text_muted)),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.text_primary)
                    .child(self.title),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(c.text_muted)
                    .child(self.subtitle),
            )
            .when_some(self.action, |el, btn| el.child(div().pt_1().child(btn)))
    }
}

pub fn empty_state(
    icon_name: &'static str,
    title: impl Into<String>,
    subtitle: impl Into<String>,
    action: Option<AnyElement>,
) -> impl IntoElement {
    EmptyState {
        icon_name,
        title: title.into(),
        subtitle: subtitle.into(),
        action,
    }
}

#[derive(IntoElement)]
struct ConfirmDeleteButton {
    id: SharedString,
    confirming: bool,
    on_click: VoidHandler,
}

impl gpui::RenderOnce for ConfirmDeleteButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let hover_bg = c.btn_danger_hover_bg;
        let on_click = self.on_click;
        div()
            .id(self.id)
            .px_1p5()
            .py_1()
            .rounded_sm()
            .cursor_pointer()
            .when(self.confirming, |el| el.bg(c.btn_danger_bg))
            .hover(move |s| s.bg(hover_bg))
            .child(if self.confirming {
                div()
                    .text_xs()
                    .text_color(c.btn_danger_text)
                    .child("Confirm?")
                    .into_any_element()
            } else {
                icon("trash-2", 13.0, c.btn_danger_text).into_any_element()
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                on_click(window, cx);
                cx.stop_propagation();
            })
    }
}

pub fn confirm_delete_button(
    id: impl Into<SharedString>,
    confirming: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    ConfirmDeleteButton {
        id: id.into(),
        confirming,
        on_click: Arc::new(on_click),
    }
}
