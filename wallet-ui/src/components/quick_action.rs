//! Round quick action button with a caption (Terima, Kirim, Swap, Token).

use dioxus::prelude::*;

use super::{Icon, IconName};

/// Circular icon button with a label below. A disabled action is dimmed and ignores taps.
#[component]
pub fn QuickAction(
    icon: IconName,
    label: String,
    #[props(default)] disabled: bool,
    #[props(default)] onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: "quick-action",
            r#type: "button",
            disabled,
            onclick: move |event| onclick.call(event),
            span { class: "quick-action-icon",
                Icon { name: icon, size: 22 }
            }
            span { class: "quick-action-label", "{label}" }
        }
    }
}
