//! Global stylesheet.
//!
//! The CSS is embedded at compile time and injected inline through `document::Style`, so
//! it works identically on Desktop and Android without depending on the asset pipeline.
//! Later parts append their own stylesheet to [`STYLESHEET`].

use dioxus::prelude::*;

/// All application CSS, concatenated in cascade order.
pub const STYLESHEET: &str = concat!(
    include_str!("../assets/css/theme.css"),
    "\n",
    include_str!("../assets/css/components.css"),
    "\n",
    include_str!("../assets/css/pages_onboarding.css"),
    "\n",
    include_str!("../assets/css/wallet_create.css"),
    "\n",
    include_str!("../assets/css/wallet_app.css"),
    "\n",
    include_str!("../assets/css/features.css"),
);

/// Injects [`STYLESHEET`] into the document head.
#[component]
pub fn ThemeStyles() -> Element {
    rsx! {
        document::Style { "{STYLESHEET}" }
    }
}
