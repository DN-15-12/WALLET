//! Wallet tab: the wallets on this device and the addresses of the active one.

use dioxus::prelude::*;

use crate::clipboard::copy_with_toast;
use crate::components::{AssetRow, Button, ButtonVariant, IconName};
use crate::core_bridge::{ChainInfo, all_chains};
use crate::format::shorten_address;
use crate::navigation::Route;
use crate::state::{AppState, ToastKind};
use crate::storage::{Registry, WalletRecord};

/// One wallet card.
struct WalletItem {
    id: String,
    name: String,
    networks: String,
    is_active: bool,
}

/// One address row: chain, network name, shortened address.
struct AddressItem {
    id: String,
    info: ChainInfo,
    address: String,
}

#[component]
pub fn WalletTab() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    let registry: Registry = (*app.registry.read()).clone();
    let active: Option<WalletRecord> = registry.active().cloned();
    let active_id = active.as_ref().map(|wallet| wallet.wallet_id.clone());

    let addresses: Vec<AddressItem> = match &active {
        Some(wallet) => all_chains()
            .into_iter()
            .filter_map(|info| {
                let address = wallet.address(info.chain)?.to_string();
                Some(AddressItem {
                    id: info.id(),
                    info,
                    address,
                })
            })
            .collect(),
        None => Vec::new(),
    };

    let wallets: Vec<WalletItem> = registry
        .wallets
        .iter()
        .map(|wallet| WalletItem {
            id: wallet.wallet_id.clone(),
            name: wallet.name.clone(),
            networks: format!("{} jaringan", wallet.accounts.len()),
            is_active: active_id.as_deref() == Some(wallet.wallet_id.as_str()),
        })
        .collect();

    rsx! {
        main { class: "screen",
            h1 { class: "title-lg tab-title", "Wallet" }

            div { class: "wallet-list",
                for wallet in wallets {
                    button {
                        key: "{wallet.id}",
                        r#type: "button",
                        class: if wallet.is_active { "wallet-card wallet-card-active" } else { "wallet-card" },
                        onclick: {
                            let wallet_id = wallet.id.clone();
                            move |_| {
                                if let Err(error) = app.activate_wallet(&wallet_id) {
                                    app.show_toast(ToastKind::Error, error.describe());
                                }
                            }
                        },
                        span { class: "wallet-card-text",
                            strong { "{wallet.name}" }
                            span { "{wallet.networks}" }
                        }
                        if wallet.is_active {
                            span { class: "badge", "Aktif" }
                        }
                    }
                }
            }

            if !addresses.is_empty() {
                div { class: "section-head",
                    h2 { class: "section-title", "Alamat Wallet Aktif" }
                }
                div { class: "asset-list",
                    for item in addresses {
                        AssetRow {
                            key: "{item.id}",
                            chain_id: item.id.clone(),
                            symbol: item.info.symbol.clone(),
                            title: item.info.network_name.clone(),
                            subtitle: shorten_address(&item.address),
                            caption: "Salin",
                            onclick: {
                                let address = item.address.clone();
                                move |_| copy_with_toast(app, address.clone(), "Alamat disalin.")
                            },
                        }
                    }
                }
            }

            div { class: "screen-footer",
                Button {
                    label: "Tambah Wallet",
                    variant: ButtonVariant::Outline,
                    leading: IconName::Plus,
                    onclick: move |_| {
                        app.reset_wallet_flow();
                        let _ = navigator.push(Route::ChooseOption {});
                    },
                }
            }
        }
    }
}
