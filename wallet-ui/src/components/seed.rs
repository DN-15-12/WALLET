//! Components for showing and verifying a recovery phrase.

use dioxus::prelude::*;

/// Numbered grid of recovery phrase slots. A `None` slot is rendered as an empty
/// placeholder, which the verification step uses for words that were not picked yet.
#[component]
pub fn SeedGrid(slots: Vec<Option<String>>) -> Element {
    let items: Vec<(usize, usize, Option<String>)> = slots
        .into_iter()
        .enumerate()
        .map(|(index, word)| (index, index + 1, word))
        .collect();

    rsx! {
        ol { class: "seed-grid",
            for (index, number, word) in items {
                li {
                    key: "{index}",
                    class: if word.is_some() { "seed-slot" } else { "seed-slot seed-slot-empty" },
                    span { class: "seed-index", "{number}" }
                    if let Some(text) = word.as_ref() {
                        span { class: "seed-word", "{text}" }
                    }
                }
            }
        }
    }
}

/// Pill button that offers one word during phrase verification.
#[component]
pub fn WordChip(
    label: String,
    #[props(default)] picked: bool,
    #[props(default)] onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: if picked { "word-chip word-chip-picked" } else { "word-chip" },
            r#type: "button",
            disabled: picked,
            onclick: move |event| onclick.call(event),
            "{label}"
        }
    }
}
