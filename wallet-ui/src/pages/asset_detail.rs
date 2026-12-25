//! One asset: price, balance, actions and contract details.

use block_explorers::get_block_explorers;
use dioxus::prelude::*;

use super::support::holding;
use crate::clipboard::copy_with_toast;
use crate::components::{
    Button, ButtonVariant, ChainAvatar, IconName, Notice, NoticeKind, ScreenHeader,
};
use crate::core_bridge::chain_id;
use crate::format::{HIDDEN_VALUE, format_fiat, format_percent, shorten_address};
use crate::links::open_url;
use crate::navigation::receive_route;
use crate::state::{AppState, ToastKind};

#[component]
pub fn AssetDetail(asset_id: String) -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    let effect_id = asset_id.clone();
    use_effect(move || {
        let asset = app.catalog.peek().get(&effect_id).cloned();
        let wallet = app.registry.peek().active().cloned();
        if let (Some(asset), Some(wallet)) = (asset, wallet) {
            app.refresh_balances(&wallet, std::slice::from_ref(&asset));
            spawn(app.load_prices(vec![asset]));
        }
    });

    let Some(asset) = app.asset_by_id(&asset_id) else {
        return rsx! {
            main { class: "screen",
                ScreenHeader { title: "Aset" }
                p { class: "empty-state", "Aset tidak ditemukan." }
            }
        };
    };

    let wallet = app.active_wallet();
    let address = wallet
        .as_ref()
        .and_then(|w| w.address(asset.chain))
        .map(str::to_string);
    let owned = wallet.as_ref().and_then(|w| holding(app, w, asset.clone()));
    let settings = (*app.settings.read()).clone();
    let price = app.price(&asset.id());
    let watched = app.watchlist().iter().any(|item| item.id() == asset.id());

    let price_text = price
        .map(|p| format_fiat(p.price, &settings.currency))
        .unwrap_or_else(|| "Harga belum tersedia".to_string());
    let change_text = price
        .map(|p| format_percent(p.change_24h))
        .unwrap_or_default();
    let change_class = match price {
        Some(p) if p.change_24h < 0.0 => "change-down",
        Some(_) => "change-up",
        None => "change-none",
    };
    let (amount_text, value_text) = match &owned {
        Some(_) if settings.hide_balances => (HIDDEN_VALUE.to_string(), HIDDEN_VALUE.to_string()),
        Some(item) => (item.amount_text.clone(), item.value_text.clone()),
        None => ("—".to_string(), "—".to_string()),
    };
    let network = asset.network_name();
    let title = asset.symbol.clone();
    let name = asset.name.clone();
    let avatar_chain = chain_id(asset.chain);
    let symbol = asset.symbol.clone();
    let contract = asset.token_id.clone();
    let contract_short = contract.as_deref().map(shorten_address);
    let chain = asset.chain;
    let toggle_asset = asset.clone();
    let explorer_address = address.clone();
    let watch_label = if watched {
        "Sembunyikan dari Beranda"
    } else {
        "Tampilkan di Beranda"
    };

    rsx! {
        main { class: "screen",
            ScreenHeader { title }

            div { class: "screen-body create-body",
                div { class: "asset-hero",
                    ChainAvatar { chain_id: avatar_chain, symbol, size: 64 }
                    p { class: "text-dim caption", "{name} · {network}" }
                    strong { class: "title-xl", "{price_text}" }
                    span { class: "caption {change_class}", "{change_text}" }
                }

                div { class: "info-list",
                    div { class: "info-row",
                        span { "Saldo" }
                        strong { "{amount_text}" }
                    }
                    div { class: "info-row",
                        span { "Nilai" }
                        strong { "{value_text}" }
                    }
                    if let Some(short) = contract_short {
                        div { class: "info-row",
                            span { "Kontrak" }
                            button {
                                class: "link-button",
                                r#type: "button",
                                onclick: move |_| {
                                    if let Some(full) = contract.clone() {
                                        copy_with_toast(app, full, "Alamat kontrak disalin.");
                                    }
                                },
                                "{short} (salin)"
                            }
                        }
                    }
                }

                div { class: "action-row",
                    Button {
                        label: "Terima",
                        leading: IconName::ArrowDown,
                        onclick: move |_| {
                            let _ = navigator.push(receive_route(chain));
                        },
                    }
                    Button { label: "Kirim", leading: IconName::ArrowUp, disabled: true }
                    Button { label: "Swap", leading: IconName::Swap, disabled: true }
                }

                if address.is_none() {
                    Notice {
                        kind: NoticeKind::Warning,
                        text: "Wallet ini tidak memiliki alamat di jaringan aset tersebut.",
                    }
                }
            }

            div { class: "screen-footer",
                Button {
                    label: watch_label,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        if let Err(error) = app.toggle_watch(&toggle_asset) {
                            app.show_toast(ToastKind::Error, error.describe());
                        }
                    },
                }
                Button {
                    label: "Lihat Alamat di Explorer",
                    variant: ButtonVariant::Ghost,
                    leading: IconName::Globe,
                    disabled: explorer_address.is_none(),
                    onclick: move |_| {
                        let Some(address) = explorer_address.clone() else {
                            return;
                        };
                        if let Some(explorer) = get_block_explorers(chain).first() {
                            open_url(app, &explorer.get_address_url(&address));
                        }
                    },
                }
            }
        }
    }
}
