//! Home tab: total balance, quick actions and the watched assets of the active wallet.

use dioxus::prelude::*;
use primitives::Chain;

use super::support::{Holding, fiat_value, holding, primary_chain};
use crate::clipboard::copy_with_toast;
use crate::components::{AssetRow, Icon, IconName, LogoMark, QuickAction};
use crate::core_bridge::{TrackedAsset, chain_id, default_watchlist};
use crate::format::{HIDDEN_VALUE, format_fiat, shorten_address};
use crate::navigation::{Route, receive_route};
use crate::state::{AppState, ToastKind, balance_key};

/// One row of "Aset Saya".
struct Row {
    id: String,
    chain_key: String,
    symbol: String,
    title: String,
    subtitle: String,
    value: String,
    amount: String,
}

#[component]
pub fn Home() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    // Without a wallet this tab makes no sense (for example after deleting the last wallet).
    use_effect(move || {
        if app.registry.read().is_empty() {
            let _ = navigator.replace(Route::Welcome {});
        }
    });

    // When the tab opens: load balances that are not known yet and refresh the prices.
    use_effect(move || {
        let wallet = app.registry.peek().active().cloned();
        let Some(wallet) = wallet else {
            return;
        };
        let assets: Vec<TrackedAsset> = app
            .settings
            .peek()
            .watchlist
            .clone()
            .unwrap_or_else(default_watchlist);
        let pending: Vec<TrackedAsset> = assets
            .iter()
            .filter(|asset| {
                wallet.address(asset.chain).is_some_and(|address| {
                    app.balances
                        .peek()
                        .get(&balance_key(asset, address))
                        .is_none()
                })
            })
            .cloned()
            .collect();
        app.refresh_balances(&wallet, &pending);
        spawn(app.load_prices(assets));
    });

    let Some(wallet) = app.active_wallet() else {
        return rsx! {
            main { class: "screen" }
        };
    };

    let settings = (*app.settings.read()).clone();
    let hidden = settings.hide_balances;
    let currency = settings.currency.clone();

    let holdings: Vec<Holding> = app
        .watchlist()
        .into_iter()
        .filter_map(|asset| holding(app, &wallet, asset))
        .collect();
    let total: f64 = holdings.iter().filter_map(|item| item.value).sum();
    let idr_total: f64 = holdings
        .iter()
        .filter_map(|item| {
            let price = app.idr_price(&item.asset.id())?;
            fiat_value(&item.balance, item.asset.decimals, Some(price.price))
        })
        .sum();
    let incomplete = holdings.iter().any(|item| item.value.is_none());

    let total_text = if hidden {
        HIDDEN_VALUE.to_string()
    } else {
        format_fiat(total, &currency)
    };
    let secondary_text = if currency == "IDR" || hidden {
        String::new()
    } else {
        format!("≈ {}", format_fiat(idr_total, "IDR"))
    };
    let status_note = if app.price_error.read().is_some() {
        "Harga tidak dapat dimuat."
    } else if incomplete {
        "Sebagian saldo atau harga belum dimuat."
    } else {
        ""
    };

    let rows: Vec<Row> = holdings
        .into_iter()
        .map(|item| {
            let asset = item.asset;
            let subtitle = if asset.is_native() {
                asset.symbol.clone()
            } else {
                format!("{} · {}", asset.symbol, asset.network_name())
            };
            Row {
                id: asset.id(),
                chain_key: chain_id(asset.chain),
                symbol: asset.symbol.clone(),
                title: asset.name.clone(),
                subtitle,
                value: if hidden {
                    HIDDEN_VALUE.to_string()
                } else {
                    item.value_text
                },
                amount: if hidden {
                    HIDDEN_VALUE.to_string()
                } else {
                    item.amount_text
                },
            }
        })
        .collect();

    let primary = primary_chain(&wallet);
    let receive_chain = primary.unwrap_or(Chain::Ethereum);
    let primary_address = primary
        .and_then(|chain| wallet.address(chain))
        .map(str::to_string);
    let short_address = primary_address
        .as_deref()
        .map(shorten_address)
        .unwrap_or_default();
    let unread = app.activities.read().iter().filter(|item| !item.read).count();

    let wallet_name = wallet.name.clone();
    let refresh_wallet = wallet.clone();
    let copy_address = primary_address.clone();

    rsx! {
        main { class: "screen home",
            header { class: "home-header",
                div { class: "home-brand",
                    LogoMark { size: 30 }
                    span { class: "home-brand-name", "DNWALLET" }
                }
                div { class: "home-actions",
                    button {
                        class: "icon-btn bell",
                        r#type: "button",
                        "aria-label": "Notifikasi",
                        onclick: move |_| {
                            let _ = navigator.push(Route::Notifications {});
                        },
                        Icon { name: IconName::Bell, size: 20 }
                        if unread > 0 {
                            span { class: "bell-dot" }
                        }
                    }
                    button {
                        class: "icon-btn",
                        r#type: "button",
                        "aria-label": "Pengaturan",
                        onclick: move |_| {
                            let _ = navigator.push(Route::Settings {});
                        },
                        Icon { name: IconName::Settings, size: 20 }
                    }
                }
            }

            section { class: "balance-card",
                div { class: "balance-top",
                    span { class: "balance-label", "Total Balance" }
                    button {
                        class: "balance-icon",
                        r#type: "button",
                        "aria-label": "Tampilkan atau sembunyikan saldo",
                        onclick: move |_| {
                            if let Err(error) = app
                                .update_settings(|s| s.hide_balances = !s.hide_balances)
                            {
                                app.show_toast(ToastKind::Error, error.describe());
                            }
                        },
                        Icon {
                            name: if hidden { IconName::EyeOff } else { IconName::Eye },
                            size: 16,
                        }
                    }
                    button {
                        class: "balance-icon balance-refresh",
                        r#type: "button",
                        "aria-label": "Muat ulang saldo dan harga",
                        onclick: move |_| {
                            let assets = app.watchlist();
                            app.refresh_balances(&refresh_wallet, &assets);
                            spawn(app.load_prices(assets));
                        },
                        Icon { name: IconName::Refresh, size: 16 }
                    }
                }
                strong { class: "balance-amount", "{total_text}" }
                span { class: "balance-secondary", "{secondary_text}" }
                div { class: "balance-footer",
                    span { class: "balance-wallet", "{wallet_name}" }
                    button {
                        class: "balance-address",
                        r#type: "button",
                        "aria-label": "Salin alamat",
                        onclick: move |_| {
                            if let Some(address) = copy_address.clone() {
                                copy_with_toast(app, address, "Alamat disalin.");
                            }
                        },
                        span { "{short_address}" }
                        Icon { name: IconName::Copy, size: 14 }
                    }
                }
            }
            p { class: "caption text-faint balance-note", "{status_note}" }

            div { class: "quick-actions",
                QuickAction {
                    icon: IconName::ArrowDown,
                    label: "Terima",
                    onclick: move |_| {
                        let _ = navigator.push(receive_route(receive_chain));
                    },
                }
                QuickAction { icon: IconName::ArrowUp, label: "Kirim", disabled: true }
                QuickAction { icon: IconName::Swap, label: "Swap", disabled: true }
                QuickAction {
                    icon: IconName::Grid,
                    label: "Token",
                    onclick: move |_| {
                        let _ = navigator.push(Route::Tokens {});
                    },
                }
            }

            div { class: "section-head",
                h2 { class: "section-title", "Aset Saya" }
                button {
                    class: "link-button",
                    r#type: "button",
                    onclick: move |_| {
                        let _ = navigator.push(Route::Tokens {});
                    },
                    "Lihat Semua"
                }
            }
            div { class: "asset-list",
                for row in rows {
                    AssetRow {
                        key: "{row.id}",
                        chain_id: row.chain_key.clone(),
                        symbol: row.symbol.clone(),
                        title: row.title.clone(),
                        subtitle: row.subtitle.clone(),
                        value: row.value.clone(),
                        caption: row.amount.clone(),
                        onclick: {
                            let asset_id = row.id.clone();
                            move |_| {
                                let _ = navigator
                                    .push(Route::AssetDetail {
                                        asset_id: asset_id.clone(),
                                    });
                            }
                        },
                    }
                }
            }
        }
    }
}
