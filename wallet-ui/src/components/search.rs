//! Search field and filter chips.

use dioxus::prelude::*;

use super::{Icon, IconName};

/// Rounded search input bound to a signal.
#[component]
pub fn SearchField(mut value: Signal<String>, #[props(default)] placeholder: String) -> Element {
    let current = value.read().clone();

    rsx! {
        label { class: "search-field",
            Icon { name: IconName::Search, size: 18 }
            input {
                class: "search-input",
                r#type: "search",
                value: "{current}",
                placeholder: "{placeholder}",
                autocomplete: "off",
                autocapitalize: "off",
                spellcheck: "false",
                oninput: move |event| value.set(event.value()),
            }
        }
    }
}

/// Horizontal row of exclusive filter chips.
#[component]
pub fn FilterChips(options: Vec<String>, selected: usize, onselect: EventHandler<usize>) -> Element {
    rsx! {
        div { class: "filter-chips", role: "group",
            for (index, label) in options.into_iter().enumerate() {
                button {
                    key: "{index}",
                    r#type: "button",
                    class: if index == selected { "filter-chip filter-chip-active" } else { "filter-chip" },
                    onclick: move |_| onselect.call(index),
                    "{label}"
                }
            }
        }
    }
}
