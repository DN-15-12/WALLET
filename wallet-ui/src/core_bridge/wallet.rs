//! Wallet helpers built on GemWallet Core.

use gem_keystore::Mnemonic;
use gemstone::keystore::GemStoredWallet;
use zeroize::Zeroizing;

use super::BridgeError;
use crate::storage::{WalletAccount, WalletRecord};

/// Number of words of a newly generated recovery phrase.
pub const PHRASE_WORD_COUNT: usize = 12;

/// Generates a fresh BIP-39 recovery phrase with the Core's `Mnemonic::generate`.
/// The words are wiped from memory when the returned value is dropped.
pub fn generate_phrase() -> Result<Zeroizing<Vec<String>>, BridgeError> {
    Ok(Mnemonic::generate(PHRASE_WORD_COUNT)?)
}

/// Converts the Core's description of a stored wallet into the UI registry record.
pub(super) fn record_from_stored(stored: GemStoredWallet, name: String) -> WalletRecord {
    WalletRecord {
        wallet_id: stored.wallet_id,
        keystore_id: stored.keystore_id,
        name,
        accounts: stored
            .accounts
            .into_iter()
            .map(|account| WalletAccount {
                chain: account.chain,
                address: account.address,
                derivation_path: account.derivation_path,
            })
            .collect(),
    }
}
