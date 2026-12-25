//! Thin adapter between the UI and GemWallet Core (`gemstone`).
//!
//! Only APIs that exist in the Core source are wrapped here. The Core is consumed
//! read-only: nothing in this module re-implements or alters wallet logic.

mod assets;
mod catalog;
mod error;
mod keystore;
mod network;
mod transfer;
mod wallet;

pub use assets::{TrackedAsset, default_watchlist, known_tokens};
pub use catalog::{ChainInfo, all_chains, chain_id, featured_chains, parse_chain};
pub use error::BridgeError;
pub use keystore::KeystoreHandle;
pub use network::{MarketPrice, NetworkHandle};
pub use transfer::{PreparedTransfer, TransferDraft};
pub use wallet::generate_phrase;
