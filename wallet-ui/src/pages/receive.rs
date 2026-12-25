//! Receive screen: address and QR code of the active wallet on one chain.

use dioxus::prelude::*;
use primitives::Chain;

use crate::clipboard::copy_with_toast;
use crate::components::{
    Button, ButtonVariant, IconName, Notice, NoticeKind, QrImage, ScreenHeader,
};
use crate::core_bridge::{ChainInfo, featured_chains, parse_chain};
use crate::navigation::receive_route;
use crate::state::AppState;

/// Number of chains offered as quick switches.
const SWITCH_COUNT: usize = 6;

/// One chain chip.
struct ChainChip {
    id: String,
    chain: Chain,
    label: String,
    is_current: bool,
}

#[component]
pub fn Receive(chain_id: String) -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    let chain = parse_chain(&chain_id).unwrap_or(Chain::Ethereum);
    let info = ChainInfo::of(chain);
    let wallet = app.active_wallet();
    let address = wallet
        .as_ref()
        .and_then(|w| w.address(chain))
        .map(str::to_string);

    // Quick switches: the featured chains, plus the current one when it is not among them.
    let mut chains = featured_chains(SWITCH_COUNT);
    if !chains.contains(&chain) {
        chains.insert(0, chain);
    }
    let chips: Vec<ChainChip> = chains
        .into_iter()
        .map(|candidate| {
            let candidate_info = ChainInfo::of(candidate);
            ChainChip {
                id: candidate_info.id(),
                chain: candidate,
                label: candidate_info.network_name,
                is_current: candidate == chain,
            }
        })
        .collect();

    let title = format!("Terima {}", info.symbol);
    let warning = format!(
        "Hanya kirim aset di jaringan {} ke alamat ini. Aset dari jaringan lain dapat hilang.",
        info.network_name
    );
    let network_name = info.network_name.clone();
    let copy_source = address.clone();

    rsx! {
        main { class: "screen",
            ScreenHeader { title }

            div { class: "filter-chips receive-chips", role: "group",
                for chip in chips {
                    button {
                        key: "{chip.id}",
                        r#type: "button",
                        class: if chip.is_current { "filter-chip filter-chip-active" } else { "filter-chip" },
                        onclick: {
                            let target = chip.chain;
                            move |_| {
                                let _ = navigator.replace(receive_route(target));
                            }
                        },
                        "{chip.label}"
                    }
                }
            }

            div { class: "screen-body receive-body",
                if let Some(address) = address {
                    QrImage { data: address.clone() }
                    div { class: "receive-address",
                        span { class: "caption text-dim", "Alamat {network_name} Anda" }
                        strong { class: "receive-address-text", "{address}" }
                    }
                    Notice { kind: NoticeKind::Warning, text: warning }
                } else {
                    Notice {
                        kind: NoticeKind::Danger,
                        text: "Wallet ini tidak memiliki alamat untuk jaringan tersebut.",
                    }
                }
            }

            div { class: "screen-footer",
                Button {
                    label: "Salin Alamat",
                    leading: IconName::Copy,
                    disabled: copy_source.is_none(),
                    onclick: move |_| {
                        if let Some(text) = copy_source.clone() {
                            copy_with_toast(app, text, "Alamat disalin.");
                        }
                    },
                }
                Button {
                    label: "Kembali",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| navigator.go_back(),
                }
            }
        }
    }
}
