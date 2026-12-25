//! Password input with a show/hide toggle.

use dioxus::prelude::*;

use super::{Icon, IconName};

/// Labelled password field bound to a signal. The value is hidden until the user taps the
/// eye button. Autofill/suggestion hints are disabled for secret input.
#[component]
pub fn PasswordField(
    label: String,
    mut value: Signal<String>,
    #[props(default)] placeholder: String,
) -> Element {
    let mut visible = use_signal(|| false);
    let is_visible = *visible.read();

    let input_type = if is_visible { "text" } else { "password" };
    let toggle_label = if is_visible {
        "Sembunyikan password"
    } else {
        "Tampilkan password"
    };
    let toggle_icon = if is_visible {
        IconName::EyeOff
    } else {
        IconName::Eye
    };
    let current_value = value.read().clone();

    rsx! {
        label { class: "field",
            span { class: "field-label", "{label}" }
            span { class: "field-control",
                input {
                    class: "field-input",
                    r#type: "{input_type}",
                    value: "{current_value}",
                    placeholder: "{placeholder}",
                    autocomplete: "new-password",
                    autocapitalize: "off",
                    spellcheck: "false",
                    oninput: move |event| value.set(event.value()),
                }
                button {
                    class: "field-toggle",
                    r#type: "button",
                    "aria-label": "{toggle_label}",
                    onclick: move |_| visible.set(!is_visible),
                    Icon { name: toggle_icon, size: 20 }
                }
            }
        }
    }
}
