// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use gpui::App;
use klpod221_ui::theme::Theme;

/// Applies the active global `Theme` (`gpui::Global`) with the given appearance mode,
/// accent color hex (e.g. `0x84cc16`), and resolved OS UI font.
pub fn apply_theme(cx: &mut App, is_light: bool, accent_hex: u32) {
    let theme = if is_light {
        Theme::light()
    } else {
        Theme::dark()
    }
    .with_accent(accent_hex)
    .with_resolved_ui_font(cx);

    cx.set_global(theme);
}
