// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use semver::Version;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Metadata about the latest available GitHub release.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub available: bool,
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub notes: Option<String>,
    pub pub_date: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LatestJson {
    version: String,
    notes: Option<String>,
    pub_date: Option<String>,
}

/// Returns `true` if `latest` is strictly newer than `current` according to semver.
/// Leading `v` prefixes are stripped automatically.
pub fn is_version_newer(latest: &str, current: &str) -> bool {
    let clean_latest = latest.trim().trim_start_matches('v');
    let clean_current = current.trim().trim_start_matches('v');

    match (Version::parse(clean_latest), Version::parse(clean_current)) {
        (Ok(l), Ok(c)) => l > c,
        _ => clean_latest != clean_current,
    }
}

/// Checks `https://github.com/{repo_slug}/releases/latest/download/latest.json`
/// for a newer release than `current_version`.
pub async fn check_github_latest(
    repo_slug: &str,
    current_version: &str,
) -> Result<UpdateInfo, String> {
    let slug = repo_slug.trim().trim_matches('/');
    let url = format!("https://github.com/{slug}/releases/latest/download/latest.json");

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(format!("{slug}/{current_version}"))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch update manifest from {url}: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Update check returned HTTP {}", resp.status()));
    }

    let manifest: LatestJson = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse latest.json: {e}"))?;

    let latest_clean = manifest.version.trim().trim_start_matches('v').to_string();
    let available = is_version_newer(&latest_clean, current_version);

    Ok(UpdateInfo {
        available,
        current_version: current_version.trim().trim_start_matches('v').to_string(),
        latest_version: latest_clean.clone(),
        release_url: format!("https://github.com/{slug}/releases/tag/v{latest_clean}"),
        notes: manifest.notes,
        pub_date: manifest.pub_date,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions_with_optional_v_prefix() {
        assert!(is_version_newer("v0.2.0", "0.1.0"));
        assert!(is_version_newer("0.1.0", "0.1.0-beta.1"));
        assert!(!is_version_newer("v0.1.0", "0.1.0"));
        assert!(!is_version_newer("0.1.0-beta.1", "0.1.0"));
        assert!(!is_version_newer("1.0.0", "1.2.0"));
    }
}
