<div align="center">
    <h1>klpod221-kit: Shared Ecosystem Foundation</h1>
    <p>Multi-crate workspace providing cross-platform design tokens (GPUI + Vue/Tauri), pure-Rust core utilities, bundled Lucide SVG icons, reusable GPUI components, and app shell helpers for the klpod221 desktop ecosystem.</p>
    <img src="https://img.shields.io/badge/License-MIT-34d399?style=for-the-badge&labelColor=111827" alt="License">
    <img src="https://img.shields.io/badge/GPUI-0.3-38bdf8?style=for-the-badge&labelColor=111827" alt="GPUI 0.3">
</div>

## Workspace Layout

| Path | Crate / Artifact | Purpose |
| --- | --- | --- |
| `tokens/` | `palette.json` + `generate.mjs` | Single Source of Truth generating Rust tokens (`generated_tokens.rs`) and CSS variables (`tokens/dist/klpod221-theme.css`) for Tauri + Vue apps |
| `crates/klpod221-core` | `klpod221-core` | Pure-Rust utilities (**zero UI deps** — usable by both GPUI & Tauri): `AppPaths`, rotating `tracing` `logging`, and optional `updater` (`latest.json` + `semver`) |
| `crates/klpod221-vault` | `klpod221-vault` | Pure-Rust encrypted secret vault (**zero UI deps**): AES-256-GCM + Argon2id + `zeroize` + `VaultFile` JSON envelope + optional OS `keychain` (`keyring`) |
| `crates/klpod221-ui` | `klpod221-ui` | GPUI 0.3 component library, dynamic `Theme` (`gpui::Global`), `ControlSize` scale, **bundled 103 Lucide SVGs** (`UiKitAssets` + `CompositeAssetSource`) |
| `crates/klpod221-gpui` | `klpod221-gpui` | GPUI app shell foundation: `TokioRuntime` bridge (`spawn_to_gpui`) and `apply_theme` controller |

## Quick Usage

### 1. GPUI Apps (`kerminal`, `kreq`, DB Client)

```toml
[dependencies]
klpod221-core = "0.3"
klpod221-ui = { version = "0.3", features = ["full"] }
klpod221-gpui = "0.3"
```

```rust
use klpod221_core::logging::{self, LogConfig};
use klpod221_gpui::{apply_theme, TokioRuntime};
use klpod221_ui::{CompositeAssetSource, UiKitAssets};

let _log_guard = logging::init(&LogConfig::new(
    "com.klpod221.kreq",
    "kreq.log",
    "warn,kreq=info,kreq_core=info,klpod221_ui=info",
));

let assets = CompositeAssetSource::new(MyAppAssets, UiKitAssets);
gpui_platform::application().with_assets(assets).run(|cx| {
    apply_theme(cx, false, 0x84cc16);
});
```

### 2. Tauri + Vue Apps (Mail Client)

- Rust backend (`src-tauri/Cargo.toml`): depend on `klpod221-core = { version = "0.3", features = ["updater"] }` (zero GPUI dependency).
- Vue frontend: import `tokens/dist/klpod221-theme.css` and toggle `[data-theme="light"]` / `[data-theme="dark"]` on `<html>`.

## Design Tokens

```bash
# Regenerate Rust + CSS outputs after editing tokens/palette.json
node tokens/generate.mjs

# Verify outputs are up to date (used in CI)
node tokens/generate.mjs --check
```

## Development & Verification

```bash
node tokens/generate.mjs --check
cargo check --workspace --no-default-features
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features
cargo run -p klpod221-ui --example showcase
```

## Publishing to crates.io

Publish crates in dependency order:

```bash
cargo publish -p klpod221-core
cargo publish -p klpod221-vault
cargo publish -p klpod221-ui
cargo publish -p klpod221-gpui
```

> **Note:** Feature `terminal-themes` in `klpod221-ui` is kept temporarily for backwards compatibility with Kerminal and will move back into `kerminal-term` in Phase 2.

## License

- Source code: **MIT** — see [LICENSE](LICENSE).
- Bundled Lucide icon paths: **ISC / MIT** — see [LICENSE-LUCIDE](LICENSE-LUCIDE).
