//! Assets the UI tracks: native coins and tokens.

use primitives::{Asset, AssetId, AssetType, Chain, known_assets};
use serde::{Deserialize, Serialize};

use super::ChainInfo;

/// A native coin or token, with the metadata needed to show and send it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackedAsset {
    pub chain: Chain,
    /// Token contract / mint; `None` for the chain's native coin.
    pub token_id: Option<String>,
    pub name: String,
    pub symbol: String,
    pub decimals: u32,
    pub asset_type: AssetType,
}

impl TrackedAsset {
    pub fn from_asset(asset: &Asset) -> Self {
        Self {
            chain: asset.id.chain,
            token_id: asset.id.token_id.clone(),
            name: asset.name.clone(),
            symbol: asset.symbol.clone(),
            decimals: asset.decimals,
            asset_type: asset.asset_type.clone(),
        }
    }

    pub fn native(chain: Chain) -> Self {
        Self::from_asset(&Asset::from_chain(chain))
    }

    pub fn asset_id(&self) -> AssetId {
        AssetId {
            chain: self.chain,
            token_id: self.token_id.clone(),
        }
    }

    /// Stable identifier, e.g. `ethereum` or `ethereum_0xdAC1…`.
    pub fn id(&self) -> String {
        self.asset_id().to_string()
    }

    pub fn is_native(&self) -> bool {
        self.token_id.is_none()
    }

    pub fn is_stablecoin(&self) -> bool {
        matches!(self.symbol.as_str(), "USDT" | "USDC")
    }

    /// Network the asset lives on, e.g. "Ethereum".
    pub fn network_name(&self) -> String {
        ChainInfo::of(self.chain).network_name
    }

    /// The Core representation used to build transactions.
    pub fn to_core(&self) -> Asset {
        Asset::new(
            self.asset_id(),
            self.name.clone(),
            self.symbol.clone(),
            self.decimals,
            self.asset_type.clone(),
        )
    }
}

/// Well-known tokens shipped with the Core (`primitives::known_assets`).
pub fn known_tokens() -> Vec<TrackedAsset> {
    [
        TrackedAsset::from_asset(&known_assets::ETHEREUM_USDT),
        TrackedAsset::from_asset(&known_assets::ETHEREUM_USDC),
        TrackedAsset::from_asset(&known_assets::SMARTCHAIN_USDT),
        TrackedAsset::from_asset(&known_assets::SMARTCHAIN_USDC),
        TrackedAsset::from_asset(&known_assets::TRON_USDT),
        TrackedAsset::from_asset(&known_assets::SOLANA_USDT),
        TrackedAsset::from_asset(&known_assets::SOLANA_USDC),
        TrackedAsset::from_asset(&known_assets::ARBITRUM_USDT),
        TrackedAsset::from_asset(&known_assets::BASE_USDC),
        TrackedAsset::from_asset(&known_assets::POLYGON_USDC),
        TrackedAsset::from_asset(&known_assets::AVALANCHE_USDT),
    ]
    .to_vec()
}

/// Assets shown on the home screen before the user customises the list.
pub fn default_watchlist() -> Vec<TrackedAsset> {
    let natives = [
        Chain::Ethereum,
        Chain::Bitcoin,
        Chain::SmartChain,
        Chain::Solana,
        Chain::Tron,
    ];
    let mut list: Vec<TrackedAsset> = natives.into_iter().map(TrackedAsset::native).collect();
    list.push(TrackedAsset::from_asset(&known_assets::ETHEREUM_USDT));
    list.push(TrackedAsset::from_asset(&known_assets::ETHEREUM_USDC));
    list.push(TrackedAsset::from_asset(&known_assets::SMARTCHAIN_USDT));
    list
}
