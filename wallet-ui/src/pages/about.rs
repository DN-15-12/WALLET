//! About screen.

use dioxus::prelude::*;

use crate::components::{LogoMark, ScreenHeader};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[component]
pub fn About() -> Element {
    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Tentang Aplikasi" }

            div { class: "screen-body about-body",
                LogoMark { size: 88 }
                h1 { class: "wordmark about-name", "DNWALLET" }
                p { class: "text-dim", "Versi {VERSION}" }
                p { class: "about-text",
                    "Wallet crypto non-custodial. Kunci wallet dienkripsi di perangkat ini dan dikelola oleh GemWallet Core."
                }
            }
        }
    }
}
