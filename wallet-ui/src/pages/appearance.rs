//! "Tampilan": theme, display currency and hiding balances.

use dioxus::prelude::*;

use crate::components::{FilterChips, ScreenHeader};
use crate::state::{AppState, ToastKind};
use crate::storage::{Settings, ThemeMode};

/// Fiat currencies offered.
const CURRENCIES: [&str; 6] = ["USD", "IDR", "EUR", "SGD", "MYR", "JPY"];

const THEMES: [(ThemeMode, &str); 3] = [
    (ThemeMode::Dark, "Gelap"),
    (ThemeMode::Light, "Terang"),
    (ThemeMode::System, "Ikuti Sistem"),
];

/// Persists a change and reports a failure.
fn change(app: AppState, apply: impl FnOnce(&mut Settings)) {
    if let Err(error) = app.update_settings(apply) {
        app.show_toast(ToastKind::Error, error.describe());
    }
}

#[component]
pub fn Appearance() -> Element {
    let app = use_context::<AppState>();
    let settings = (*app.settings.read()).clone();
    let currency_index = CURRENCIES
        .iter()
        .position(|code| *code == settings.currency)
        .unwrap_or(0);
    let options: Vec<String> = CURRENCIES.iter().map(|code| code.to_string()).collect();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Tampilan" }

            h2 { class: "section-title option-heading", "Tema" }
            div { class: "settings-list",
                for (position, &(mode, label)) in THEMES.iter().enumerate() {
                    button {
                        key: "{position}",
                        r#type: "button",
                        class: "option-row",
                        onclick: move |_| change(app, move |s| s.theme = mode),
                        span { {label} }
                        span { class: if settings.theme == mode { "radio radio-on" } else { "radio" } }
                    }
                }
            }

            h2 { class: "section-title option-heading", "Mata Uang" }
            FilterChips {
                options,
                selected: currency_index,
                onselect: move |index: usize| {
                    if let Some(code) = CURRENCIES.get(index) {
                        change(app, |s| s.currency = code.to_string());
                    }
                },
            }

            h2 { class: "section-title option-heading", "Privasi" }
            div { class: "settings-list",
                button {
                    r#type: "button",
                    class: "option-row",
                    onclick: move |_| change(app, |s| s.hide_balances = !s.hide_balances),
                    span { "Sembunyikan saldo" }
                    span { class: if settings.hide_balances { "switch switch-on" } else { "switch" } }
                }
            }
        }
    }
}
