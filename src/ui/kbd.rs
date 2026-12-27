// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use crate::ui::size::ControlSize;
use gpui::{div, px, App, FontWeight, IntoElement, ParentElement, Styled, Window};

/// Monospace keyboard shortcut keycap pill.
#[derive(IntoElement)]
pub struct Kbd {
    label: String,
    size: ControlSize,
}

impl Kbd {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            size: ControlSize::Xs,
        }
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
}

impl gpui::RenderOnce for Kbd {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::active(cx);
        let c = &theme.colors;
        let (px_val, py_val, font_size) = match self.size {
            ControlSize::Xs => (6.0, 2.0, 10.5),
            ControlSize::Sm => (7.0, 2.5, 11.0),
            ControlSize::Md => (8.0, 3.0, 12.0),
            ControlSize::Lg => (10.0, 4.0, 13.0),
            ControlSize::Xl => (12.0, 5.0, 14.0),
        };

        div()
            .flex_shrink_0()
            .px(px(px_val))
            .py(px(py_val))
            .rounded_md()
            .bg(c.bg_tertiary)
            .border_1()
            .border_b_2()
            .border_color(c.border_strong)
            .font_family(theme.mono_font.clone())
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(font_size))
            .line_height(px(font_size + 1.0))
            .text_color(c.text_secondary)
            .child(self.label)
    }
}
