// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

//! Bundled Lucide SVG icons and composable `AssetSource` helper for GPUI apps.

use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

#[cfg(feature = "bundled-icons")]
#[derive(rust_embed::RustEmbed)]
#[folder = "assets"]
#[include = "icons/*.svg"]
struct BundledLucideIcons;

/// Serves the bundled official Lucide SVG icons (`icons/*.svg`) from `klpod221-ui`.
#[derive(Debug, Default, Clone, Copy)]
pub struct UiKitAssets;

impl AssetSource for UiKitAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        #[cfg(feature = "bundled-icons")]
        {
            Ok(BundledLucideIcons::get(path).map(|f| f.data))
        }
        #[cfg(not(feature = "bundled-icons"))]
        {
            let _ = path;
            Ok(None)
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        #[cfg(feature = "bundled-icons")]
        {
            Ok(BundledLucideIcons::iter()
                .filter(|p| p.starts_with(path))
                .map(|p| SharedString::from(p.into_owned()))
                .collect())
        }
        #[cfg(not(feature = "bundled-icons"))]
        {
            let _ = path;
            Ok(Vec::new())
        }
    }
}

/// Composes two GPUI `AssetSource`s: tries `primary` first, then falls back to `fallback`.
///
/// Typical usage in an app:
/// ```ignore
/// let assets = CompositeAssetSource::new(MyAppAssets, UiKitAssets);
/// gpui_platform::application().with_assets(assets);
/// ```
pub struct CompositeAssetSource<A, B> {
    primary: A,
    fallback: B,
}

impl<A, B> CompositeAssetSource<A, B> {
    pub fn new(primary: A, fallback: B) -> Self {
        Self { primary, fallback }
    }
}

impl<A, B> AssetSource for CompositeAssetSource<A, B>
where
    A: AssetSource,
    B: AssetSource,
{
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(asset) = self.primary.load(path)? {
            return Ok(Some(asset));
        }
        self.fallback.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut items = self.primary.list(path)?;
        for item in self.fallback.list(path)? {
            if !items.contains(&item) {
                items.push(item);
            }
        }
        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DummyPrimary;

    impl AssetSource for DummyPrimary {
        fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
            if path == "images/logo.png" {
                Ok(Some(Cow::Borrowed(b"logo")))
            } else {
                Ok(None)
            }
        }

        fn list(&self, path: &str) -> Result<Vec<SharedString>> {
            if "images/logo.png".starts_with(path) {
                Ok(vec![SharedString::from("images/logo.png")])
            } else {
                Ok(Vec::new())
            }
        }
    }

    #[test]
    fn composite_asset_source_resolves_primary_then_fallback() {
        let composite = CompositeAssetSource::new(DummyPrimary, UiKitAssets);
        assert_eq!(
            composite.load("images/logo.png").unwrap().as_deref(),
            Some(b"logo".as_slice())
        );
        #[cfg(feature = "bundled-icons")]
        assert!(composite.load("icons/search.svg").unwrap().is_some());
        assert!(composite.load("does/not/exist.bin").unwrap().is_none());
    }
}
