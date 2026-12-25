# DnWallet — wallet-ui

Antarmuka DnWallet (Rust + Dioxus 0.7) di atas GemWallet Core (`core/`, hanya dibaca).

## Pemasangan

Letakkan `Cargo.toml` dan folder `wallet-ui/` dari ZIP ini di root project `DnWallet/`,
berdampingan dengan folder `core/`. Berkas lama dengan nama sama ditimpa.

## Platform

- Desktop: fitur `desktop` (default).
- Android: fitur `mobile` (dipilih otomatis oleh `dx` untuk target Android); perlu Android SDK/NDK.

## Struktur

- `src/main.rs` → `startup.rs` → `app.rs` → `navigation.rs` (daftar rute)
- `src/state.rs` state global, `src/storage.rs` daftar wallet, `src/platform.rs` direktori data
- `src/core_bridge/` penghubung ke Core: keystore, jaringan RPC, katalog chain
- `src/components/` komponen UI, `src/pages/` layar, `assets/` CSS dan SVG

## Data di perangkat (folder `DnWallet/` di direktori data aplikasi)

- `keystore/` wallet terenkripsi oleh Core
- `wallets.json` nama wallet dan alamat publik (tanpa rahasia)

## Belum tersedia

Kirim, Swap, Browser, harga fiat, token non-native, dan pemilihan node RPC.

## Status

Hanya diperiksa secara statis, belum pernah dikompilasi atau dijalankan.
