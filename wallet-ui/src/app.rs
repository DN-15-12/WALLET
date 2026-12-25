//! Root component: provides global state, injects the stylesheet and mounts the router.

use dioxus::prelude::*;

use crate::navigation::Route;
use crate::state::AppState;
use crate::theme::ThemeStyles;

#[component]
pub fn App() -> Element {
    let state = AppState::use_new();
    use_context_provider(move || state);

    rsx! {
        document::Title { "DNWALLET" }
        ThemeStyles {}
        Router::<Route> {}
    }
}
