// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

//! Pure-Rust keyboard shortcut definitions shared across desktop apps.

use serde::{Deserialize, Serialize};

/// Platform-aware key combination (`ctrl` maps to `Cmd` on macOS and `Ctrl` elsewhere).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyBinding {
    pub key: String,
    #[serde(default, rename = "ctrlKey")]
    pub ctrl: bool,
    #[serde(default, rename = "shiftKey")]
    pub shift: bool,
    #[serde(default, rename = "altKey")]
    pub alt: bool,
}

impl KeyBinding {
    pub fn new(key: impl Into<String>, ctrl: bool, shift: bool, alt: bool) -> Self {
        Self {
            key: key.into().to_ascii_lowercase(),
            ctrl,
            shift,
            alt,
        }
    }

    /// Formats the keybinding for display (e.g. `Ctrl+Shift+P` or `Cmd+Shift+P`).
    pub fn format(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.ctrl {
            #[cfg(target_os = "macos")]
            parts.push("Cmd".to_string());
            #[cfg(not(target_os = "macos"))]
            parts.push("Ctrl".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        let key_label = match self.key.as_str() {
            "enter" => "Enter".to_string(),
            "escape" | "esc" => "Esc".to_string(),
            "tab" => "Tab".to_string(),
            "space" => "Space".to_string(),
            "comma" | "," => ",".to_string(),
            "arrowup" | "up" => "Up".to_string(),
            "arrowdown" | "down" => "Down".to_string(),
            "arrowleft" | "left" => "Left".to_string(),
            "arrowright" | "right" => "Right".to_string(),
            other if other.len() == 1 => other.to_uppercase(),
            other => {
                let mut chars = other.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            }
        };
        parts.push(key_label);
        parts.join("+")
    }

    /// Matches a normalized key name and modifier state.
    pub fn matches_raw(&self, key: &str, ctrl: bool, shift: bool, alt: bool) -> bool {
        if self.ctrl != ctrl || self.shift != shift || self.alt != alt {
            return false;
        }
        normalize_key(&self.key) == normalize_key(key)
    }
}

fn normalize_key(key: &str) -> String {
    let lower = key.to_ascii_lowercase();
    match lower.as_str() {
        "comma" => ",".to_string(),
        "esc" => "escape".to_string(),
        _ => lower,
    }
}

/// Declarative shortcut entry serving as the single source of truth for both
/// key dispatch and `Settings -> Shortcuts` display.
#[derive(Debug, Clone)]
pub struct ShortcutDef<A> {
    pub action: A,
    pub category: &'static str,
    pub label: &'static str,
    pub primary: KeyBinding,
    pub secondary: Option<KeyBinding>,
}

impl<A> ShortcutDef<A> {
    pub fn new(
        action: A,
        category: &'static str,
        label: &'static str,
        primary: KeyBinding,
    ) -> Self {
        Self {
            action,
            category,
            label,
            primary,
            secondary: None,
        }
    }

    pub fn with_secondary(mut self, secondary: KeyBinding) -> Self {
        self.secondary = Some(secondary);
        self
    }

    pub fn display_keys(&self) -> String {
        match &self.secondary {
            Some(sec) => format!("{} / {}", self.primary.format(), sec.format()),
            None => self.primary.format(),
        }
    }
}

/// Registry holding all shortcuts for an application.
#[derive(Debug, Clone)]
pub struct ShortcutRegistry<A> {
    items: Vec<ShortcutDef<A>>,
}

impl<A: Copy> ShortcutRegistry<A> {
    pub fn new(items: Vec<ShortcutDef<A>>) -> Self {
        Self { items }
    }

    pub fn items(&self) -> &[ShortcutDef<A>] {
        &self.items
    }

    pub fn match_raw(&self, key: &str, ctrl: bool, shift: bool, alt: bool) -> Option<A> {
        self.items.iter().find_map(|def| {
            if def.primary.matches_raw(key, ctrl, shift, alt)
                || def
                    .secondary
                    .as_ref()
                    .is_some_and(|sec| sec.matches_raw(key, ctrl, shift, alt))
            {
                Some(def.action)
            } else {
                None
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Action {
        Palette,
        Settings,
        Run,
    }

    #[test]
    fn formats_and_matches_bindings() {
        let palette = KeyBinding::new("p", true, true, false);
        assert!(palette.format().ends_with("+Shift+P"));
        assert!(palette.matches_raw("P", true, true, false));
        assert!(!palette.matches_raw("p", true, false, false));

        let settings = KeyBinding::new(",", true, false, false);
        assert!(settings.matches_raw("comma", true, false, false));
        assert!(settings.matches_raw(",", true, false, false));

        let reg = ShortcutRegistry::new(vec![
            ShortcutDef::new(Action::Palette, "General", "Command Palette", palette)
                .with_secondary(KeyBinding::new("p", true, false, false)),
            ShortcutDef::new(Action::Settings, "General", "Settings", settings),
            ShortcutDef::new(
                Action::Run,
                "Editor",
                "Run",
                KeyBinding::new("enter", true, false, false),
            ),
        ]);
        assert_eq!(reg.match_raw("p", true, true, false), Some(Action::Palette));
        assert_eq!(reg.match_raw("p", true, false, false), Some(Action::Palette));
        assert_eq!(
            reg.match_raw("comma", true, false, false),
            Some(Action::Settings)
        );
        assert_eq!(reg.match_raw("enter", true, false, false), Some(Action::Run));
        assert_eq!(reg.match_raw("enter", false, false, false), None);
    }
}
