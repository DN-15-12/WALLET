//! All assets with prices: built-in list, filters and search (names, symbols, contracts).

use std::collections::HashMap;

use dioxus::prelude::*;

use crate::components::{
    AssetRow, Button, ButtonVariant, FilterChips, IconName, Notice, NoticeKind, ScreenHeader,
    SearchField,
};
use crate::core_bridge::{
    ChainInfo, NetworkHandle, TrackedAsset, chain_id, default_watchlist,
};
use crate::format::{format_fiat, format_percent};
use crate::navigation::Route;
use crate::state::AppState;

const FILTER_POPULAR: usize = 1;
const FILTER_STABLE: usize = 2;

/// One row of the list.
struct TokenRow {
    id: String,
    chain_key: String,
    symbol: String,
    title: String,
    price: String,
    change: String,
    change_class: &'static str,
}

/// Natives first (most prominent chains first), then tokens by symbol.
fn sort_assets(assets: &mut [TrackedAsset]) {
    assets.sort_by_key(|asset| {
        (
            !asset.is_native(),
            -ChainInfo::of(asset.chain).rank,
            asset.symbol.clone(),
        )
    });
}

/// The assets to list for the filter and the search text.
fn listed_assets(
    catalog: &HashMap<String, TrackedAsset>,
    watched: &[TrackedAsset],
    filter: usize,
    remote: Option<&Vec<TrackedAsset>>,
    needle: &str,
) -> Vec<TrackedAsset> {
    // While searching, show the API results followed by local matches not already there.
    let mut assets: Vec<TrackedAsset> = match filter {
        FILTER_POPULAR => watched.to_vec(),
        FILTER_STABLE => catalog
            .values()
            .filter(|asset| asset.is_stablecoin())
            .cloned()
            .collect(),
        _ => catalog.values().cloned().collect(),
    };
    if !needle.is_empty() {
        assets.retain(|asset| {
            asset.name.to_lowercase().contains(needle)
                || asset.symbol.to_lowercase().contains(needle)
                || asset.token_id.as_deref().is_some_and(|id| id.to_lowercase() == needle)
                || asset.network_name().to_lowercase().contains(needle)
        });
    }
    sort_assets(&mut assets);

    match remote {
        Some(found) if !needle.is_empty() => {
            let mut merged = found.clone();
            for asset in assets {
                if !merged.iter().any(|item| item.id() == asset.id()) {
                    merged.push(asset);
                }
            }
            merged
        }
        _ => assets,
    }
}

/// Asks the Core's API for matching assets.
fn search(
    app: AppState,
    query: Signal<String>,
    mut results: Signal<Option<Vec<TrackedAsset>>>,
    mut searching: Signal<bool>,
    mut error: Signal<Option<String>>,
) {
    let text = query.peek().trim().to_string();
    if text.len() < 2 || *searching.peek() {
        return;
    }
    let network: Option<NetworkHandle> = (*app.network.peek()).clone();
    let Some(network) = network else {
        return;
    };
    searching.set(true);
    error.set(None);
    spawn(async move {
        match network.search_assets(text).await {
            Ok(found) => {
                app.remember_assets(&found);
                results.set(Some(found));
            }
            Err(failure) => error.set(Some(failure.describe())),
        }
        searching.set(false);
    });
}

#[component]
pub fn Tokens() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    let query = use_signal(String::new);
    let mut filter = use_signal(|| 0usize);
    let results = use_signal(|| None::<Vec<TrackedAsset>>);
    let searching = use_signal(|| false);
    let error = use_signal(|| None::<String>);

    // Refresh prices whenever the filter or the search results change.
    use_effect(move || {
        let selected = *filter.read();
        let found: Option<Vec<TrackedAsset>> = (*results.read()).clone();
        let watched = app
            .settings
            .peek()
            .watchlist
            .clone()
            .unwrap_or_else(default_watchlist);
        let catalog = app.catalog.peek().clone();
        let needle = query.peek().trim().to_lowercase();
        let assets = listed_assets(&catalog, &watched, selected, found.as_ref(), &needle);
        spawn(app.load_prices(assets));
    });

    let selected = *filter.read();
    let needle = query.read().trim().to_lowercase();
    let found: Option<Vec<TrackedAsset>> = (*results.read()).clone();
    let currency = app.settings.read().currency.clone();
    let watched = app.watchlist();
    let assets = {
        let catalog = app.catalog.read();
        listed_assets(&catalog, &watched, selected, found.as_ref(), &needle)
    };

    let rows: Vec<TokenRow> = assets
        .into_iter()
        .map(|asset| {
            let price = app.price(&asset.id());
            let (price_text, change, change_class) = match price {
                Some(market) => (
                    format_fiat(market.price, &currency),
                    format_percent(market.change_24h),
                    if market.change_24h < 0.0 {
                        "change-down"
                    } else {
                        "change-up"
                    },
                ),
                None => ("—".to_string(), String::new(), "change-none"),
            };
            let title = if asset.is_native() {
                asset.symbol.clone()
            } else {
                format!("{} · {}", asset.symbol, asset.network_name())
            };
            TokenRow {
                id: asset.id(),
                chain_key: chain_id(asset.chain),
                symbol: asset.symbol.clone(),
                title,
                price: price_text,
                change,
                change_class,
            }
        })
        .collect();

    let names: HashMap<String, String> = {
        let catalog = app.catalog.read();
        rows.iter()
            .filter_map(|row| catalog.get(&row.id).map(|a| (row.id.clone(), a.name.clone())))
            .collect()
    };
    let is_empty = rows.is_empty();
    let is_searching = *searching.read();
    let error_text: Option<String> = (*error.read()).clone();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Token" }

            div { class: "search-row",
                SearchField { value: query, placeholder: "Cari token, simbol, atau kontrak" }
                Button {
                    label: "Cari",
                    full_width: false,
                    loading: is_searching,
                    onclick: move |_| search(app, query, results, searching, error),
                }
            }
            FilterChips {
                options: vec!["Semua".to_string(), "Populer".to_string(), "Stablecoin".to_string()],
                selected,
                onselect: move |index| filter.set(index),
            }

            if let Some(message) = error_text {
                Notice { kind: NoticeKind::Danger, text: message }
            }

            div { class: "asset-list",
                for row in rows {
                    AssetRow {
                        key: "{row.id}",
                        chain_id: row.chain_key.clone(),
                        symbol: row.symbol.clone(),
                        title: row.title.clone(),
                        subtitle: names.get(&row.id).cloned().unwrap_or_default(),
                        value: row.price.clone(),
                        caption: row.change.clone(),
                        caption_class: row.change_class,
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
                if is_empty {
                    p { class: "empty-state", "Tidak ada aset yang cocok." }
                }
            }

            div { class: "screen-footer",
                Button {
                    label: "Tambah Token Manual",
                    variant: ButtonVariant::Outline,
                    leading: IconName::Plus,
                    onclick: move |_| {
                        let _ = navigator.push(Route::AddToken {});
                    },
                }
            }
        }
    }
}
