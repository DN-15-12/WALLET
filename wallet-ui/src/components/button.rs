//! Button component.

use dioxus::prelude::*;

use super::{Icon, IconName, Spinner};

/// Visual style of a [`Button`].
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// Filled brand colour, for the main action of a screen.
    #[default]
    Primary,
    /// Bordered, for secondary actions.
    Outline,
    /// Text only, for tertiary actions.
    Ghost,
    /// Destructive actions.
    Danger,
}

impl ButtonVariant {
    fn css_class(self) -> &'static str {
        match self {
            Self::Primary => "btn-primary",
            Self::Outline => "btn-outline",
            Self::Ghost => "btn-ghost",
            Self::Danger => "btn-danger",
        }
    }
}

/// Touch friendly button (minimum 48px tall). While `loading` is set the button shows a
/// spinner and ignores clicks.
#[component]
pub fn Button(
    label: String,
    #[props(default)] variant: ButtonVariant,
    leading: Option<IconName>,
    trailing: Option<IconName>,
    #[props(default)] disabled: bool,
    #[props(default)] loading: bool,
    #[props(default = true)] full_width: bool,
    #[props(default)] onclick: EventHandler<MouseEvent>,
) -> Element {
    let inactive = disabled || loading;
    let width_class = if full_width { "btn-block" } else { "" };
    let class = format!("btn {} {}", variant.css_class(), width_class);

    rsx! {
        button {
            class: "{class}",
            r#type: "button",
            disabled: inactive,
            "aria-busy": "{loading}",
            onclick: move |event| {
                if !inactive {
                    onclick.call(event);
                }
            },
            if loading {
                Spinner { size: 18 }
            } else if let Some(icon) = leading {
                Icon { name: icon, size: 18 }
            }
            span { class: "btn-label", "{label}" }
            if !loading {
                if let Some(icon) = trailing {
                    Icon { name: icon, size: 18 }
                }
            }
        }
    }
}
