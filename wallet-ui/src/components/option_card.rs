//! Large selectable card used for choices (for example "Buat Wallet" / "Impor Wallet").

use dioxus::prelude::*;

use super::{Icon, IconName};

/// Full-width card with an icon tile, a title, a description and a chevron.
#[component]
pub fn OptionCard(
    icon: IconName,
    title: String,
    description: String,
    #[props(default)] onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: "option-card",
            r#type: "button",
            onclick: move |event| onclick.call(event),
            span { class: "option-card-icon",
                Icon { name: icon, size: 22 }
            }
            span { class: "option-card-text",
                strong { "{title}" }
                span { "{description}" }
            }
            Icon { name: IconName::ChevronRight, size: 18, class: "option-card-chevron" }
        }
    }
}
