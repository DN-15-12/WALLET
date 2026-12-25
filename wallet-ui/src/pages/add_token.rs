//! Add a token by contract address. The metadata is read from the chain by the Core.

use dioxus::prelude::*;
use gemstone::address::validate_address;
use primitives::Chain;

use crate::components::{
    Button, FilterChips, Notice, NoticeKind, ScreenHeader, SearchField,
};
use crate::core_bridge::{ChainInfo, NetworkHandle, TrackedAsset};
use crate::state::{AppState, ToastKind};

/// Chains offered for manual token entry.
const TOKEN_CHAINS: [Chain; 9] = [
    Chain::Ethereum,
    Chain::SmartChain,
    Chain::Polygon,
    Chain::Arbitrum,
    Chain::Base,
    Chain::Optimism,
    Chain::AvalancheC,
    Chain::Tron,
    Chain::Solana,
];

/// Reads the token's name, symbol and decimals from the chain.
fn lookup(
    app: AppState,
    chain: Chain,
    contract: Signal<String>,
    mut found: Signal<Option<TrackedAsset>>,
    mut busy: Signal<bool>,
    mut error: Signal<Option<String>>,
) {
    if *busy.peek() {
        return;
    }
    let address = contract.peek().trim().to_string();
    found.set(None);
    if !validate_address(&address, chain) {
        error.set(Some("Alamat kontrak tidak valid untuk jaringan ini.".to_string()));
        return;
    }
    let network: Option<NetworkHandle> = (*app.network.peek()).clone();
    let Some(network) = network else {
        return;
    };
    busy.set(true);
    error.set(None);
    spawn(async move {
        match network.token_data(chain, address).await {
            Ok(asset) => found.set(Some(asset)),
            Err(failure) => error.set(Some(failure.describe())),
        }
        busy.set(false);
    });
}

#[component]
pub fn AddToken() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    let mut selected = use_signal(|| 0usize);
    let contract = use_signal(String::new);
    let mut found = use_signal(|| None::<TrackedAsset>);
    let busy = use_signal(|| false);
    let error = use_signal(|| None::<String>);

    let index = *selected.read();
    let chain = TOKEN_CHAINS.get(index).copied().unwrap_or(Chain::Ethereum);
    let labels: Vec<String> = TOKEN_CHAINS
        .iter()
        .map(|c| ChainInfo::of(*c).network_name)
        .collect();
    let token: Option<TrackedAsset> = (*found.read()).clone();
    let is_busy = *busy.read();
    let error_text: Option<String> = (*error.read()).clone();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Tambah Token" }

            div { class: "screen-body create-body",
                FilterChips {
                    options: labels,
                    selected: index,
                    onselect: move |value| {
                        selected.set(value);
                        found.set(None);
                    },
                }
                SearchField { value: contract, placeholder: "Alamat kontrak / mint token" }
                Button {
                    label: "Cek Token",
                    loading: is_busy,
                    onclick: move |_| lookup(app, chain, contract, found, busy, error),
                }

                if let Some(message) = error_text {
                    Notice { kind: NoticeKind::Danger, text: message }
                }

                if let Some(token) = token {
                    div { class: "info-list",
                        div { class: "info-row",
                            span { "Nama" }
                            strong { "{token.name}" }
                        }
                        div { class: "info-row",
                            span { "Simbol" }
                            strong { "{token.symbol}" }
                        }
                        div { class: "info-row",
                            span { "Desimal" }
                            strong { "{token.decimals}" }
                        }
                    }
                    Notice {
                        kind: NoticeKind::Warning,
                        text: "Nama token bisa ditiru penipu. Pastikan alamat kontrak berasal dari sumber resmi.",
                    }
                    Button {
                        label: "Tambahkan ke Beranda",
                        onclick: {
                            let token = token.clone();
                            move |_| {
                                let already = app.watchlist().iter().any(|a| a.id() == token.id());
                                let result = if already {
                                    Ok(())
                                } else {
                                    app.toggle_watch(&token)
                                };
                                match result {
                                    Ok(()) => {
                                        app.show_toast(ToastKind::Success, "Token ditambahkan.");
                                        navigator.go_back();
                                    }
                                    Err(failure) => {
                                        app.show_toast(ToastKind::Error, failure.describe());
                                    }
                                }
                            }
                        },
                    }
                }
            }
        }
    }
}
