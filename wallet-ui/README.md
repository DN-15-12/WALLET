# DnWallet — wallet-ui

DnWallet interface (Rust + Dioxus 0.7) built on top of GemWallet Core (`core/`, read-only).

> **Note:** Several features are not yet available as the project is currently under massive active development.

## Installation

Place `Cargo.toml` and the `wallet-ui/` folder from this ZIP archive into the `DnWallet/` project root, alongside the `core/` folder. Existing files with the same name will be overwritten.

## Platforms

- **Desktop:** `desktop` feature (default).
- **Android:** `mobile` feature (automatically selected by `dx` for Android targets); requires Android SDK/NDK.

## Structure

- `src/main.rs` → `startup.rs` → `app.rs` → `navigation.rs` (route list)
- `src/state.rs` global state, `src/storage.rs` wallet list, `src/platform.rs` data directory
- `src/core_bridge/` bridge to Core: keystore, RPC network, chain catalog
- `src/components/` UI components, `src/pages/` screens, `assets/` CSS and SVGs

## On-Device Data (`DnWallet/` folder in the application data directory)

- `keystore/` wallets encrypted by Core
- `wallets.json` wallet names and public addresses (no secrets stored)
- 
