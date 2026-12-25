//! List rows: assets and settings entries.

use dioxus::prelude::*;

use super::{ChainAvatar, Icon, IconName};

/// Row describing one asset: badge, name, and an amount on the right.
#[component]
pub fn AssetRow(
    chain_id: String,
    symbol: String,
    title: String,
    subtitle: String,
    #[props(default)] value: String,
    caption: Option<String>,
    /// Extra class of the caption, e.g. to colour a price change.
    #[props(default)] caption_class: String,
    #[props(default)] onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: "asset-row",
            r#type: "button",
            onclick: move |event| onclick.call(event),
            ChainAvatar { chain_id, symbol }
            span { class: "asset-row-text",
                strong { "{title}" }
                span { "{subtitle}" }
            }
            span { class: "asset-row-value",
                strong { "{value}" }
                if let Some(text) = caption {
                    span { class: "{caption_class}", "{text}" }
                }
            }
        }
    }
}

/// Settings entry: icon tile, title, optional subtitle and a chevron.
#[component]
pub fn SettingsRow(
    icon: IconName,
    title: String,
    subtitle: Option<String>,
    #[props(default)] danger: bool,
    #[props(default)] onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: if danger { "settings-row settings-row-danger" } else { "settings-row" },
            r#type: "button",
            onclick: move |event| onclick.call(event),
            span { class: "settings-row-icon",
                Icon { name: icon, size: 20 }
            }
            span { class: "settings-row-text",
                strong { "{title}" }
                if let Some(text) = subtitle {
                    span { "{text}" }
                }
            }
            Icon { name: IconName::ChevronRight, size: 18, class: "settings-row-chevron" }
        }
    }
}
