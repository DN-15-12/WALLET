//! "Pilih Opsi": choose between creating a new wallet and importing an existing one.

use dioxus::prelude::*;
use dioxus::router::Navigator;

use crate::components::{Icon, IconName, OptionCard, ScreenHeader};
use crate::navigation::{WalletEntry, entry_route};
use crate::state::AppState;

/// Opens the flow for `entry`, always starting from a clean slate (fresh phrase, no old result).
fn open_entry(app: AppState, navigator: Navigator, entry: WalletEntry) {
    app.reset_wallet_flow();
    let _ = navigator.push(entry_route(entry));
}

#[component]
pub fn ChooseOption() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Pilih Opsi" }

            div { class: "choose-list",
                OptionCard {
                    icon: IconName::Plus,
                    title: "Buat Wallet",
                    description: "Mulai wallet baru dengan seed phrase.",
                    onclick: move |_| open_entry(app, navigator, WalletEntry::Create),
                }
                OptionCard {
                    icon: IconName::Download,
                    title: "Impor Wallet",
                    description: "Gunakan seed phrase yang sudah Anda miliki.",
                    onclick: move |_| open_entry(app, navigator, WalletEntry::Import),
                }
            }

            div { class: "choose-note",
                Icon { name: IconName::ShieldCheck, size: 18 }
                span { "Keamanan Anda adalah prioritas kami." }
            }
        }
    }
}
