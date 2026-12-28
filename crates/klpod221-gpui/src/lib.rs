// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

//! Shared GPUI application shell foundation for the `klpod221` desktop ecosystem.

pub mod runtime;
pub mod theme_controller;

pub use runtime::TokioRuntime;
pub use theme_controller::apply_theme;
