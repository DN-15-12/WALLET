//! Completion screen after a wallet was created or imported.

use dioxus::prelude::*;

use crate::components::{Button, Icon, IconName, Illustration, IllustrationKind};
use crate::core_bridge::ChainInfo;
use crate::format::shorten_address;
use crate::navigation::Route;
use crate::pages::support::primary_chain;
use crate::state::AppState;

#[component]
pub fn SetupDone() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();
    let added = app.added;

    // Opened without a result (should not happen in the normal flow): start over.
    use_effect(move || {
        if added.read().is_none() {
            let _ = navigator.replace(Route::ChooseOption {});
        }
    });

    let wallet = (*added.read()).clone();
    let name = wallet.as_ref().map(|w| w.name.clone()).unwrap_or_default();
    let address_line = wallet.as_ref().and_then(|w| {
        let chain = primary_chain(w)?;
        let address = w.address(chain)?;
        Some((ChainInfo::of(chain).network_name, shorten_address(address)))
    });
    let network_count = wallet.as_ref().map(|w| w.accounts.len());

    rsx! {
        main { class: "screen",
            div { class: "screen-body done-body",
                Illustration { kind: IllustrationKind::Shield }
                div { class: "create-copy",
                    h1 { class: "title-xl", "Wallet Siap Digunakan" }
                    p { class: "text-dim",
                        "\"{name}\" tersimpan terenkripsi di perangkat ini."
                    }
                }

                if let Some((network, address)) = address_line {
                    div { class: "done-card",
                        span { class: "caption text-dim", "Alamat {network}" }
                        strong { class: "done-address", "{address}" }
                    }
                }
                if let Some(count) = network_count {
                    p { class: "caption text-dim done-networks",
                        Icon { name: IconName::Check, size: 16 }
                        span { "Alamat dibuat untuk {count} jaringan." }
                    }
                }
            }

            div { class: "screen-footer",
                Button {
                    label: "Buka Beranda",
                    trailing: IconName::ArrowRight,
                    onclick: move |_| {
                        let _ = navigator.replace(Route::Home {});
                    },
                }
            }
        }
    }
}
