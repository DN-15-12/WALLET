//! Splash screen: runs the start-up sequence and routes to the first real screen.

use dioxus::prelude::*;

use crate::components::{Button, ButtonVariant, LogoMark, Spinner};
use crate::navigation::post_boot_route;
use crate::state::{AppState, BootFailure, BootState};

#[component]
pub fn Splash() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    // Start-up runs once, when the splash screen is first shown.
    use_hook(move || {
        spawn(app.run_boot());
    });

    // Leave the splash screen as soon as start-up has finished.
    use_effect(move || {
        let ready = match &*app.boot.read() {
            BootState::Ready { has_wallets } => Some(*has_wallets),
            _ => None,
        };
        if let Some(has_wallets) = ready {
            let _ = navigator.replace(post_boot_route(has_wallets));
        }
    });

    let boot: BootState = (*app.boot.read()).clone();
    let status = match boot {
        BootState::Failed(failure) => failure_status(app, failure),
        BootState::Starting | BootState::Ready { .. } => rsx! {
            Spinner { size: 28 }
            span { "Loading..." }
        },
    };

    rsx! {
        main { class: "screen splash",
            div { class: "splash-brand",
                LogoMark { size: 96 }
                h1 { class: "wordmark", "DNWALLET" }
                p { class: "tagline", "Your Crypto. Your Control." }
            }
            div { class: "splash-status", role: "status", {status} }
        }
    }
}

/// Error message with a retry button.
fn failure_status(app: AppState, failure: BootFailure) -> Element {
    rsx! {
        p { class: "splash-error", "{failure.message}" }
        p { class: "splash-detail", "{failure.detail}" }
        Button {
            label: "Coba lagi",
            variant: ButtonVariant::Outline,
            full_width: false,
            onclick: move |_| {
                spawn(app.run_boot());
            },
        }
    }
}
