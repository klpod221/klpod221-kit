// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use crate::ui::size::ControlSize;
use gpui::{div, px, relative, App, IntoElement, ParentElement, Styled, Window};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressTone {
    Accent,
    Success,
    Warning,
    Danger,
}

/// Reusable stateless `RenderOnce` linear progress bar.
#[derive(IntoElement)]
pub struct ProgressBar {
    value: f32,
    tone: ProgressTone,
    height: f32,
}

impl ProgressBar {
    /// Creates a progress bar clamped to `0.0..=1.0`.
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            tone: ProgressTone::Accent,
            height: 4.0,
        }
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn tone(mut self, tone: ProgressTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn success(mut self) -> Self {
        self.tone = ProgressTone::Success;
        self
    }

    pub fn warning(mut self) -> Self {
        self.tone = ProgressTone::Warning;
        self
    }

    pub fn danger(mut self) -> Self {
        self.tone = ProgressTone::Danger;
        self
    }

    pub fn height(mut self, height_px: f32) -> Self {
        self.height = height_px.max(2.0);
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.height = match size {
            ControlSize::Xs | ControlSize::Sm => 4.0,
            ControlSize::Md => 6.0,
            ControlSize::Lg | ControlSize::Xl => 8.0,
        };
        self
    }
}

impl gpui::RenderOnce for ProgressBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::active(cx);
        let c = &theme.colors;
        let fill_color = match self.tone {
            ProgressTone::Accent => c.accent,
            ProgressTone::Success => gpui::rgb(if theme.is_light { 0x059669 } else { 0x34d399 }),
            ProgressTone::Warning => gpui::rgb(if theme.is_light { 0xd97706 } else { 0xf59e0b }),
            ProgressTone::Danger => gpui::rgb(if theme.is_light { 0xdc2626 } else { 0xef4444 }),
        };

        div()
            .w_full()
            .h(px(self.height))
            .rounded_full()
            .bg(c.bg_primary)
            .overflow_hidden()
            .child(
                div()
                    .h_full()
                    .w(relative(self.value))
                    .rounded_full()
                    .bg(fill_color),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_bar_clamps_out_of_range_values() {
        assert_eq!(ProgressBar::new(-0.5).value(), 0.0);
        assert_eq!(ProgressBar::new(0.42).value(), 0.42);
        assert_eq!(ProgressBar::new(1.8).value(), 1.0);
    }
}
