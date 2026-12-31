// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

//! GPUI keystroke matching helpers for [`klpod221_core::shortcuts`].

use gpui::Keystroke;
use klpod221_core::shortcuts::{KeyBinding, ShortcutRegistry};

/// Returns true if `ks` matches `binding`, mapping `binding.ctrl` to `Cmd` on macOS
/// and `Ctrl` on Linux/Windows.
pub fn matches_keystroke(binding: &KeyBinding, ks: &Keystroke) -> bool {
    let primary_ctrl = if cfg!(target_os = "macos") {
        ks.modifiers.platform
    } else {
        ks.modifiers.control
    };
    binding.matches_raw(
        ks.key.as_str(),
        primary_ctrl,
        ks.modifiers.shift,
        ks.modifiers.alt,
    )
}

/// Finds the first shortcut action in `registry` matching `ks`.
pub fn match_shortcut<A: Copy>(registry: &ShortcutRegistry<A>, ks: &Keystroke) -> Option<A> {
    let primary_ctrl = if cfg!(target_os = "macos") {
        ks.modifiers.platform
    } else {
        ks.modifiers.control
    };
    registry.match_raw(
        ks.key.as_str(),
        primary_ctrl,
        ks.modifiers.shift,
        ks.modifiers.alt,
    )
}
