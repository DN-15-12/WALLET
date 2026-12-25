//! Browser tab: open web addresses and popular dApps in the system browser.

use dioxus::prelude::*;

use crate::components::{Button, IconName, Notice, NoticeKind, SearchField, SettingsRow};
use crate::links::open_url;
use crate::state::AppState;

const BOOKMARKS: [(&str, &str, &str); 6] = [
    ("Uniswap", "Tukar token di jaringan EVM", "https://app.uniswap.org"),
    ("PancakeSwap", "DEX di BNB Chain", "https://pancakeswap.finance"),
    ("Aave", "Pinjam dan simpan aset", "https://app.aave.com"),
    ("OpenSea", "Pasar NFT", "https://opensea.io"),
    ("Jupiter", "DEX di Solana", "https://jup.ag"),
    ("Etherscan", "Penjelajah blok Ethereum", "https://etherscan.io"),
];

/// Percent-encodes a search query.
fn percent_encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

/// Turns the input into an http(s) URL: addresses are completed, anything else is searched.
/// Other URL schemes are refused.
fn normalize_url(input: &str) -> Option<String> {
    let text = input.trim();
    if text.is_empty() {
        return None;
    }
    if text.starts_with("https://") || text.starts_with("http://") {
        return Some(text.to_string());
    }
    if text.contains("://") {
        return None;
    }
    if text.contains('.') && !text.contains(char::is_whitespace) && !text.contains(':') {
        return Some(format!("https://{text}"));
    }
    Some(format!("https://duckduckgo.com/?q={}", percent_encode(text)))
}

#[component]
pub fn Browser() -> Element {
    let app = use_context::<AppState>();
    let query = use_signal(String::new);

    rsx! {
        main { class: "screen",
            h1 { class: "title-lg tab-title", "Browser" }

            div { class: "search-row",
                SearchField { value: query, placeholder: "Alamat web atau kata kunci" }
                Button {
                    label: "Buka",
                    full_width: false,
                    onclick: move |_| {
                        if let Some(url) = normalize_url(&query.peek()) {
                            open_url(app, &url);
                        }
                    },
                }
            }

            Notice {
                kind: NoticeKind::Info,
                text: "Situs dibuka di browser sistem. Menghubungkan wallet ke dApp (WalletConnect) belum tersedia.",
            }

            h2 { class: "section-title option-heading", "dApp Populer" }
            div { class: "settings-list",
                for (index, &(name, about, url)) in BOOKMARKS.iter().enumerate() {
                    SettingsRow {
                        key: "{index}",
                        icon: IconName::Globe,
                        title: name,
                        subtitle: about,
                        onclick: move |_| open_url(app, url),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_input() {
        assert_eq!(
            normalize_url("app.uniswap.org"),
            Some("https://app.uniswap.org".to_string())
        );
        assert_eq!(normalize_url("ftp://example.com"), None);
        assert_eq!(
            normalize_url("harga eth"),
            Some("https://duckduckgo.com/?q=harga%20eth".to_string())
        );
    }
}
