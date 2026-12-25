//! Supported networks and the RPC node the Core uses for each of them.

use std::collections::HashMap;

use dioxus::prelude::*;

use super::support::host_of;
use crate::components::{AssetRow, Notice, NoticeKind, ScreenHeader};
use crate::core_bridge::{ChainInfo, NetworkHandle, all_chains};
use crate::navigation::receive_route;
use crate::state::AppState;

/// One row of the list.
struct NetworkItem {
    id: String,
    info: ChainInfo,
    subtitle: String,
}

#[component]
pub fn Networks() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();
    let mut hosts = use_signal(|| None::<HashMap<String, String>>);

    // Ask the Core which node it uses per chain (no network traffic: these are its defaults).
    use_hook(move || {
        spawn(async move {
            let network: Option<NetworkHandle> = (*app.network.peek()).clone();
            let mut found = HashMap::new();
            if let Some(network) = network {
                for info in all_chains() {
                    if let Ok(urls) = network.node_urls(info.chain).await {
                        if let Some(url) = urls.first() {
                            found.insert(info.id(), host_of(url));
                        }
                    }
                }
            }
            hosts.set(Some(found));
        });
    });

    let known: Option<HashMap<String, String>> = (*hosts.read()).clone();
    let items: Vec<NetworkItem> = all_chains()
        .into_iter()
        .map(|info| {
            let id = info.id();
            let node = match &known {
                Some(map) => map.get(&id).cloned().unwrap_or_else(|| "—".to_string()),
                None => "Memuat…".to_string(),
            };
            NetworkItem {
                subtitle: format!("{} · {}", info.symbol, node),
                id,
                info,
            }
        })
        .collect();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Jaringan" }

            Notice {
                kind: NoticeKind::Info,
                text: "Saat memuat saldo, alamat wallet Anda dikirim ke node RPC jaringan terkait. Aplikasi memakai node bawaan GemWallet Core.",
            }

            div { class: "asset-list",
                for item in items {
                    AssetRow {
                        key: "{item.id}",
                        chain_id: item.id.clone(),
                        symbol: item.info.symbol.clone(),
                        title: item.info.network_name.clone(),
                        subtitle: item.subtitle.clone(),
                        onclick: {
                            let target = item.info.chain;
                            move |_| {
                                let _ = navigator.push(receive_route(target));
                            }
                        },
                    }
                }
            }
        }
    }
}
