//! Screen header with back navigation.

use dioxus::prelude::*;

use super::{Icon, IconName};

/// Header row with a back button (history back), a centered title and a spacer that
/// keeps the title centered.
#[component]
pub fn ScreenHeader(title: String, #[props(default = true)] show_back: bool) -> Element {
    let navigator = use_navigator();

    rsx! {
        header { class: "screen-header",
            if show_back {
                button {
                    class: "icon-btn",
                    r#type: "button",
                    "aria-label": "Kembali",
                    onclick: move |_| navigator.go_back(),
                    Icon { name: IconName::ArrowLeft, size: 22 }
                }
            } else {
                span {}
            }
            h1 { class: "screen-header-title", "{title}" }
            span {}
        }
    }
}
