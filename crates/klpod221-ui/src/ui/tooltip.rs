// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use crate::ui::icon::icon;
use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, rgb, rgba, AnyView, App, AppContext, Context, ElementId, InteractiveElement,
    IntoElement, MouseButton, ParentElement, Pixels, Render, SharedString,
    StatefulInteractiveElement, Styled, Window,
};
use std::sync::Arc;

struct SimpleTooltip {
    text: SharedString,
}

impl Render for SimpleTooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        div()
            .px_2p5()
            .py_1()
            .rounded_md()
            .bg(c.bg_tertiary)
            .border_1()
            .border_color(c.border_strong)
            .shadow_md()
            .max_w(px(360.0))
            .text_xs()
            .text_color(c.text_primary)
            .child(self.text.clone())
    }
}

/// Create a GPUI tooltip view styled with the active `Theme`.
pub fn tooltip_view(text: impl Into<SharedString>, cx: &mut App) -> AnyView {
    let text = text.into();
    cx.new(|_| SimpleTooltip { text }).into()
}

/// Wrap any element with a hover tooltip.
pub fn with_tooltip(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    child: impl IntoElement,
) -> impl IntoElement {
    let text = text.into();
    div()
        .id(id.into())
        .flex()
        .items_center()
        .tooltip(move |_window, cx| tooltip_view(text.clone(), cx))
        .child(child)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusPillTone {
    Success,
    Danger,
    Warning,
    Info,
}

type PillClickHandler = Arc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Compact flat inline status pill with semantic icon, truncated label, optional hover tooltip,
/// and optional click handler (e.g. next to Test Connection / Check for Updates).
#[derive(IntoElement)]
pub struct StatusPill {
    id: ElementId,
    label: SharedString,
    tone: StatusPillTone,
    tooltip: Option<SharedString>,
    max_width: Pixels,
    on_click: Option<PillClickHandler>,
}

impl StatusPill {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tone: StatusPillTone::Info,
            tooltip: None,
            max_width: px(230.0),
            on_click: None,
        }
    }

    pub fn tone(mut self, tone: StatusPillTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    pub fn max_width(mut self, width: Pixels) -> Self {
        self.max_width = width;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Arc::new(handler));
        self
    }
}

impl gpui::RenderOnce for StatusPill {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::active(cx);
        let c = theme.colors;
        let is_light = theme.is_light;

        let (fg, bg, border, icon_name) = match self.tone {
            StatusPillTone::Success => (
                rgb(if is_light { 0x047857 } else { 0x10b981 }),
                rgba(0x10b9811a),
                rgba(0x10b98155),
                "check",
            ),
            StatusPillTone::Danger => (
                c.btn_danger_text,
                c.btn_danger_bg,
                c.btn_danger_border,
                "triangle-alert",
            ),
            StatusPillTone::Warning => (
                rgb(if is_light { 0xb45309 } else { 0xf59e0b }),
                rgba(0xf59e0b1a),
                rgba(0xf59e0b55),
                "triangle-alert",
            ),
            StatusPillTone::Info => (c.accent, c.accent_bg, c.accent_border, "info"),
        };

        let mut el = div()
            .id(self.id)
            .h(px(26.0))
            .max_w(self.max_width)
            .px_2()
            .rounded_md()
            .border_1()
            .border_color(border)
            .bg(bg)
            .flex()
            .items_center()
            .gap_1p5()
            .when_some(self.tooltip, |el, tip| {
                el.tooltip(move |_, cx| tooltip_view(tip.clone(), cx))
            })
            .child(icon(icon_name, 12.0, fg))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .text_color(fg)
                    .child(self.label),
            );

        if let Some(cb) = self.on_click {
            el = el
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cb(window, cx);
                    cx.stop_propagation();
                });
        }
        el
    }
}
