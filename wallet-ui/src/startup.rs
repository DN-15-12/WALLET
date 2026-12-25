//! Application launch configuration for Desktop and Android.
//!
//! `dx` (0.7.x) enables the `desktop` feature on Linux/Windows/macOS and the `mobile`
//! feature on Android/iOS. The `desktop!` / `mobile!` macros expand to `()` when their
//! feature is off, so exactly one platform configuration is applied per build.

use dioxus::prelude::*;

use crate::app::App;

#[cfg(not(any(feature = "desktop", feature = "mobile")))]
compile_error!("wallet-ui needs the `desktop` or `mobile` feature (dx selects it per platform).");

/// RGBA used behind the webview before the first paint (matches `--bg` in theme.css).
#[cfg(any(feature = "desktop", feature = "mobile"))]
const BACKGROUND_RGBA: (u8, u8, u8, u8) = (6, 10, 24, 255);

/// Extra `<head>` markup. The renderer already injects a viewport meta tag, so only the
/// colour scheme hints are added here.
#[cfg(any(feature = "desktop", feature = "mobile"))]
const DOCUMENT_HEAD: &str = r##"<meta name="color-scheme" content="dark"><meta name="theme-color" content="#060A18">"##;

/// Starts the Dioxus application with the configuration for the active platform.
pub fn launch() {
    LaunchBuilder::new()
        .with_cfg(desktop! { desktop_config() })
        .with_cfg(mobile! { mobile_config() })
        .launch(App);
}

#[cfg(feature = "desktop")]
fn desktop_config() -> dioxus::desktop::Config {
    use dioxus::desktop::{Config, LogicalSize, WindowBuilder};

    let window = WindowBuilder::new()
        .with_title("DNWALLET")
        .with_window_icon(window_icon())
        .with_inner_size(LogicalSize::new(430.0, 860.0))
        .with_min_inner_size(LogicalSize::new(360.0, 640.0));

    Config::new()
        .with_window(window)
        .with_menu(None)
        .with_background_color(BACKGROUND_RGBA)
        .with_custom_head(DOCUMENT_HEAD.to_string())
}

/// The "DN" mark as raw 64x64 RGBA pixels. A bad icon is skipped instead of stopping start-up.
#[cfg(feature = "desktop")]
fn window_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    const PIXELS: &[u8] = include_bytes!("../assets/window_icon_64.rgba");
    dioxus::desktop::tao::window::Icon::from_rgba(PIXELS.to_vec(), 64, 64).ok()
}

#[cfg(feature = "mobile")]
fn mobile_config() -> dioxus::mobile::Config {
    dioxus::mobile::Config::new()
        .with_background_color(BACKGROUND_RGBA)
        .with_custom_head(DOCUMENT_HEAD.to_string())
}
