//! Helpers shared by several pages.

use number_formatter::BigNumberFormatter;
use primitives::Chain;
use dioxus::prelude::ReadableExt;
    
use crate::core_bridge::TrackedAsset;
use crate::format::{format_fiat, format_units};
use crate::state::{AppState, BalanceState};
use crate::storage::WalletRecord;

/// Maximum number of fraction digits shown for a balance.
pub const MAX_FRACTION_DIGITS: usize = 6;

/// Text for a balance in its current state, e.g. `0.5 ETH`, `Memuat…` or `—`.
pub fn balance_display(state: Option<BalanceState>, decimals: u32, symbol: &str) -> String {
    match state {
        Some(BalanceState::Loaded(raw)) => {
            format!("{} {}", format_units(&raw, decimals, MAX_FRACTION_DIGITS), symbol)
        }
        Some(BalanceState::Loading) => "Memuat…".to_string(),
        Some(BalanceState::Failed(_)) | None => "—".to_string(),
    }
}

/// Fiat value of a loaded balance, when both the balance and the price are known.
pub fn fiat_value(state: &Option<BalanceState>, decimals: u32, price: Option<f64>) -> Option<f64> {
    match (state, price) {
        (Some(BalanceState::Loaded(raw)), Some(price)) => {
            Some(BigNumberFormatter::f64_value(raw, decimals) * price)
        }
        _ => None,
    }
}

/// Everything a list needs to show one asset of the active wallet. Calling it subscribes the
/// component to the balance and price of the asset.
pub struct Holding {
    pub asset: TrackedAsset,
    pub balance: Option<BalanceState>,
    pub amount_text: String,
    pub value: Option<f64>,
    pub value_text: String,
}

pub fn holding(app: AppState, wallet: &WalletRecord, asset: TrackedAsset) -> Option<Holding> {
    let address = wallet.address(asset.chain)?.to_string();
    let balance = app.balance(&asset, &address);
    let price = app.price(&asset.id()).map(|p| p.price);
    let value = fiat_value(&balance, asset.decimals, price);
    let currency = app.settings.read().currency.clone();
    let amount_text = balance_display(balance.clone(), asset.decimals, &asset.symbol);
    let value_text = value
        .map(|v| format_fiat(v, &currency))
        .unwrap_or_else(|| "—".to_string());
    Some(Holding {
        asset,
        balance,
        amount_text,
        value,
        value_text,
    })
}

/// The chain shown first for a wallet: Ethereum when available, otherwise its first account.
pub fn primary_chain(wallet: &WalletRecord) -> Option<Chain> {
    if wallet.address(Chain::Ethereum).is_some() {
        Some(Chain::Ethereum)
    } else {
        wallet.accounts.first().map(|account| account.chain)
    }
}

/// Host part of a URL, e.g. `https://node.example.com/rpc` becomes `node.example.com`.
pub fn host_of(url: &str) -> String {
    let without_scheme = url.split("://").nth(1).unwrap_or(url);
    without_scheme
        .split('/')
        .next()
        .unwrap_or(without_scheme)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_host() {
        assert_eq!(host_of("https://node.example.com/rpc"), "node.example.com");
        assert_eq!(host_of("node.example.com"), "node.example.com");
    }

    #[test]
    fn displays_balance_states() {
        assert_eq!(balance_display(None, 18, "ETH"), "—");
        assert_eq!(balance_display(Some(BalanceState::Loading), 18, "ETH"), "Memuat…");
        assert_eq!(
            balance_display(
                Some(BalanceState::Loaded("2500000000000000000".to_string())),
                18,
                "ETH"
            ),
            "2.5 ETH"
        );
    }
}
