//! Decorative vector illustrations used on onboarding screens.

use dioxus::prelude::*;

/// Available illustrations.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IllustrationKind {
    /// Wallet with coins.
    Wallet,
    /// Shield with a check mark.
    Shield,
    /// Connected blocks (networks).
    Cubes,
}

impl IllustrationKind {
    fn svg(self) -> &'static str {
        match self {
            Self::Wallet => include_str!("../../assets/svg/illustration_wallet.svg"),
            Self::Shield => include_str!("../../assets/svg/illustration_shield.svg"),
            Self::Cubes => include_str!("../../assets/svg/illustration_cubes.svg"),
        }
    }
}

/// Renders an illustration. It is decorative and hidden from assistive technology.
#[component]
pub fn Illustration(kind: IllustrationKind) -> Element {
    rsx! {
        div {
            class: "illustration",
            "aria-hidden": "true",
            dangerous_inner_html: kind.svg(),
        }
    }
}
