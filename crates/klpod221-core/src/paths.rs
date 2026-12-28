// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use std::path::PathBuf;

/// Standardized OS directories for an application identified by `app_id`
/// (e.g. `"com.klpod221.kreq"`, `"com.klpod221.kdb"`, `"com.klpod221.kmail"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    app_id: String,
}

impl AppPaths {
    pub fn new(app_id: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
        }
    }

    pub fn app_id(&self) -> &str {
        &self.app_id
    }

    /// Returns `<data_dir>/<app_id>`, falling back to `./<app_id>`.
    pub fn data_dir(&self) -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
            .join(&self.app_id)
    }

    /// Returns `<config_dir>/<app_id>`, falling back to `./<app_id>`.
    pub fn config_dir(&self) -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
            .join(&self.app_id)
    }

    /// Returns `<data_dir>/<app_id>/logs`.
    pub fn logs_dir(&self) -> PathBuf {
        self.data_dir().join("logs")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_paths_scopes_directories_by_app_id() {
        let paths = AppPaths::new("com.klpod221.kreq");
        assert_eq!(paths.app_id(), "com.klpod221.kreq");
        assert!(paths.data_dir().ends_with("com.klpod221.kreq"));
        assert!(paths.config_dir().ends_with("com.klpod221.kreq"));
        assert!(paths.logs_dir().ends_with("com.klpod221.kreq/logs"));
    }
}
