//! Static information about the chains supported by the Core.

use std::str::FromStr;

use primitives::{Chain, ChainAsset};

/// Display information about a chain and its native asset.
#[derive(Debug, Clone, PartialEq)]
pub struct ChainInfo {
    pub chain: Chain,
    /// Network name, e.g. "BNB Chain".
    pub network_name: String,
    /// Native asset name.
    pub name: String,
    /// Native asset ticker, e.g. "ETH".
    pub symbol: String,
    pub decimals: u32,
    /// The Core's popularity rank (higher is more prominent).
    pub rank: i32,
}

impl ChainInfo {
    pub fn of(chain: Chain) -> Self {
        let chain_asset = ChainAsset::from_chain(chain);
        Self {
            chain,
            network_name: chain_asset.network_name,
            name: chain_asset.asset.name,
            symbol: chain_asset.asset.symbol,
            decimals: chain_asset.asset.decimals,
            rank: chain.rank(),
        }
    }

    /// Stable identifier used in routes and as storage keys ("ethereum", "smartchain", ...).
    pub fn id(&self) -> String {
        chain_id(self.chain)
    }
}

/// Stable lowercase identifier of a chain.
pub fn chain_id(chain: Chain) -> String {
    AsRef::<str>::as_ref(&chain).to_string()
}

/// Parses an identifier produced by [`chain_id`].
pub fn parse_chain(id: &str) -> Option<Chain> {
    Chain::from_str(id).ok()
}

/// All supported chains, most prominent first (ties by name).
pub fn all_chains() -> Vec<ChainInfo> {
    let mut chains: Vec<ChainInfo> = Chain::all().into_iter().map(ChainInfo::of).collect();
    chains.sort_by(|a, b| {
        b.rank
            .cmp(&a.rank)
            .then_with(|| a.network_name.cmp(&b.network_name))
    });
    chains
}

/// The most prominent chains, shown on the home screen.
pub fn featured_chains(count: usize) -> Vec<Chain> {
    all_chains()
        .into_iter()
        .take(count)
        .map(|info| info.chain)
        .collect()
}
