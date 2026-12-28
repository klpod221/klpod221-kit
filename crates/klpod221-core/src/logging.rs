// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::paths::AppPaths;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{fmt, EnvFilter};

/// Configuration for structured logging with stderr output and daily rotating log files.
#[derive(Debug, Clone)]
pub struct LogConfig {
    /// Reverse-DNS application identifier (e.g. `"com.klpod221.kreq"`).
    pub app_id: String,
    /// Rolling log file prefix (e.g. `"kreq.log"`).
    pub file_prefix: String,
    /// Default `RUST_LOG` filter when the environment variable is unset.
    pub default_filter: String,
}

impl LogConfig {
    pub fn new(
        app_id: impl Into<String>,
        file_prefix: impl Into<String>,
        default_filter: impl Into<String>,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            file_prefix: file_prefix.into(),
            default_filter: default_filter.into(),
        }
    }
}

/// Initializes structured logging with both stderr output and daily rotating log files
/// under `<data_dir>/<app_id>/logs/<file_prefix>`.
///
/// Bridges existing `log::*` calls across workspace crates via `tracing_log`.
/// The returned `WorkerGuard` must be kept alive for the lifetime of `main()`.
pub fn init(config: &LogConfig) -> Option<WorkerGuard> {
    let _ = tracing_log::LogTracer::init();

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(config.default_filter.as_str()));

    let log_dir = AppPaths::new(&config.app_id).logs_dir();

    if std::fs::create_dir_all(&log_dir).is_ok() {
        let file_appender = tracing_appender::rolling::daily(&log_dir, &config.file_prefix);
        let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

        let _ = tracing_subscriber::registry()
            .with(env_filter)
            .with(fmt::layer().with_writer(std::io::stderr))
            .with(fmt::layer().with_ansi(false).with_writer(non_blocking))
            .try_init();

        Some(guard)
    } else {
        let _ = tracing_subscriber::registry()
            .with(env_filter)
            .with(fmt::layer().with_writer(std::io::stderr))
            .try_init();

        None
    }
}
