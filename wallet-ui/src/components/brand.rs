//! Brand mark.

use dioxus::prelude::*;

const LOGO_MARK_SVG: &str = include_str!("../../assets/svg/logo_mark.svg");

/// The DnWallet blue "DN" monogram as inline vector artwork.
#[component]
pub fn LogoMark(#[props(default = 64)] size: u32) -> Element {
    rsx! {
        span {
            class: "logo-mark",
            role: "img",
            "aria-label": "Logo DNWALLET",
            style: "width: {size}px; height: {size}px;",
            dangerous_inner_html: LOGO_MARK_SVG,
        }
    }
}
