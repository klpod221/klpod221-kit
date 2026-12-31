// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use crate::ui::icon::icon;
use gpui::{
    div, px, App, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    Styled, Window,
};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Warning,
    Info,
}

impl ToastKind {
    pub fn default_duration(&self) -> std::time::Duration {
        match self {
            Self::Success | Self::Info => std::time::Duration::from_millis(3500),
            Self::Warning => std::time::Duration::from_secs(5),
            Self::Error => std::time::Duration::from_secs(7),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ToastMessage {
    pub id: u64,
    pub kind: ToastKind,
    pub text: String,
}

type DismissCallback = Arc<dyn Fn(u64, &mut App) + 'static>;

#[derive(IntoElement)]
struct ToastStack {
    toasts: Vec<ToastMessage>,
    on_dismiss: DismissCallback,
}

impl gpui::RenderOnce for ToastStack {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::active(cx);
        let c = theme.colors;
        let is_light = theme.is_light;
        let surface_hover = c.surface_hover;
        let on_dismiss = self.on_dismiss;

        div()
            .absolute()
            .bottom_4()
            .right_4()
            .flex()
            .flex_col()
            .gap_2()
            .children(self.toasts.into_iter().map(|toast| {
                let (border, icon_bg, icon_name, icon_col) = match toast.kind {
                    ToastKind::Success => {
                        if is_light {
                            (
                                gpui::rgba(0x05966966),
                                gpui::rgba(0x10b9811f),
                                "check",
                                gpui::rgb(0x059669),
                            )
                        } else {
                            (
                                gpui::rgba(0x10b98166),
                                gpui::rgba(0x10b98122),
                                "check",
                                gpui::rgb(0x34d399),
                            )
                        }
                    }
                    ToastKind::Error => (c.btn_danger_border, c.btn_danger_bg, "x", c.btn_danger_text),
                    ToastKind::Warning => {
                        if is_light {
                            (
                                gpui::rgba(0xd9770666),
                                gpui::rgba(0xf59e0b1f),
                                "triangle-alert",
                                gpui::rgb(0xb45309),
                            )
                        } else {
                            (
                                gpui::rgba(0xf59e0b66),
                                gpui::rgba(0xf59e0b22),
                                "triangle-alert",
                                gpui::rgb(0xfbbf24),
                            )
                        }
                    }
                    ToastKind::Info => (c.accent_border, c.accent_bg, "info", c.accent),
                };
                let toast_id = toast.id;
                let on_dismiss = on_dismiss.clone();

                div()
                    .min_w(px(280.0))
                    .max_w(px(460.0))
                    .px_3p5()
                    .py_2p5()
                    .rounded_lg()
                    .bg(c.bg_tertiary)
                    .border_1()
                    .border_color(border)
                    .shadow_lg()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .p_1p5()
                            .rounded_md()
                            .bg(icon_bg)
                            .child(icon(icon_name, 14.0, icon_col)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(c.text_secondary)
                            .child(toast.text),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("toast-close-{toast_id}")))
                            .p_1()
                            .rounded_md()
                            .cursor_pointer()
                            .hover(move |s| s.bg(surface_hover))
                            .child(icon("x", 13.0, c.text_muted))
                            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                on_dismiss(toast_id, cx);
                                cx.stop_propagation();
                            }),
                    )
            }))
    }
}

pub fn render_toast_stack(
    toasts: &[ToastMessage],
    on_dismiss: impl Fn(u64, &mut App) + Clone + 'static,
) -> impl IntoElement {
    ToastStack {
        toasts: toasts.to_vec(),
        on_dismiss: Arc::new(on_dismiss),
    }
}
