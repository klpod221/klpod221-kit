// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

//! Pure-Rust ecosystem foundation shared across GPUI and Tauri apps.
//!
//! This crate intentionally has **zero UI dependencies** so it can be reused by
//! desktop apps regardless of whether the frontend is GPUI or Tauri + Vue.

pub mod logging;
pub mod paths;
pub mod shortcuts;
pub mod syntax;
#[cfg(feature = "updater")]
pub mod updater;

pub use logging::{init as init_logging, LogConfig};
pub use paths::AppPaths;
pub use shortcuts::{KeyBinding, ShortcutDef, ShortcutRegistry};
#[cfg(feature = "updater")]
pub use updater::{check_github_latest, is_version_newer, UpdateInfo};
