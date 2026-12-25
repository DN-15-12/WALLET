//! Text area for typing a recovery phrase, with word counter and suggestions from the Core.

use dioxus::prelude::*;
use gemstone::mnemonic::phrase_suggestions;

use super::WordChip;

/// Number of words in the text.
fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// The word being typed, when the text does not end with a space.
fn partial_word(text: &str) -> Option<&str> {
    if text.is_empty() || text.ends_with(char::is_whitespace) {
        return None;
    }
    text.split_whitespace().last()
}

/// Replaces the word being typed with `suggestion` and adds a trailing space.
fn apply_suggestion(text: &str, suggestion: &str) -> String {
    let mut words: Vec<&str> = text.split_whitespace().collect();
    words.pop();
    let mut next = words.join(" ");
    if !next.is_empty() {
        next.push(' ');
    }
    next.push_str(suggestion);
    next.push(' ');
    next
}

/// Multi-line input for a recovery phrase. Suggestions for the word being typed come from the
/// Core's BIP-39 word list (`phrase_suggestions`).
#[component]
pub fn PhraseInput(mut value: Signal<String>) -> Element {
    let text = value.read().clone();
    let count = word_count(&text);
    let suggestions: Vec<String> = partial_word(&text)
        .map(|word| phrase_suggestions(word.to_string()))
        .unwrap_or_default();
    let counter = format!("{count} kata");

    rsx! {
        div { class: "phrase-input",
            textarea {
                class: "phrase-textarea",
                rows: 4,
                value: "{text}",
                placeholder: "Ketik atau tempel 12 kata, dipisahkan spasi",
                autocomplete: "off",
                autocapitalize: "off",
                spellcheck: "false",
                oninput: move |event| value.set(event.value()),
            }
            div { class: "phrase-meta",
                span { class: "caption text-dim", "{counter}" }
            }
            if !suggestions.is_empty() {
                div { class: "chip-row phrase-suggestions",
                    for (index, suggestion) in suggestions.into_iter().enumerate() {
                        WordChip {
                            key: "{index}",
                            label: suggestion.clone(),
                            onclick: move |_| {
                                let next = apply_suggestion(&value.peek(), &suggestion);
                                value.set(next);
                            },
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_partial_word() {
        assert_eq!(partial_word("apple log"), Some("log"));
        assert_eq!(partial_word("apple "), None);
        assert_eq!(partial_word(""), None);
    }

    #[test]
    fn applies_suggestion() {
        assert_eq!(apply_suggestion("apple log", "logic"), "apple logic ");
        assert_eq!(apply_suggestion("ap", "apple"), "apple ");
    }
}
