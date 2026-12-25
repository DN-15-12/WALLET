//! Handle to the Core's encrypted, file based keystore.
//!
//! Key derivation (Argon2id) is CPU and memory heavy, so every operation that decrypts or
//! encrypts runs on a blocking worker thread to keep the UI responsive. Passwords are
//! consumed by the Core, which wipes them.

use std::sync::Arc;

use gemstone::keystore::{GemImportType, GemKeystore};
use gemstone::models::transaction::GemSignedTransaction;
use primitives::{Chain, SignerInput};
use zeroize::Zeroizing;

use super::wallet::record_from_stored;
use super::BridgeError;
use crate::platform;
use crate::storage::WalletRecord;

/// Shared reference to a [`GemKeystore`] opened on this device.
///
/// Cloning is cheap (reference counted). Equality is identity based so the handle can be
/// stored in Dioxus signals.
#[derive(Clone)]
pub struct KeystoreHandle {
    inner: Arc<GemKeystore>,
}

impl PartialEq for KeystoreHandle {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}

/// Runs `task` on a blocking worker thread.
async fn run_blocking<T, F>(task: F) -> Result<T, BridgeError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, BridgeError> + Send + 'static,
{
    let joined = tokio::task::spawn_blocking(task)
        .await
        .map_err(|error| BridgeError::Core(format!("background task failed: {error}")))?;
    joined
}

impl KeystoreHandle {
    /// Opens (and creates, when missing) the keystore directory of this installation via
    /// `GemKeystore::new`.
    pub fn open() -> Result<Self, BridgeError> {
        let directory = platform::keystore_dir()?;
        let inner = GemKeystore::new(directory.to_string_lossy().into_owned())?;
        Ok(Self { inner })
    }

    /// Encrypts `words` with `password` and stores them as a multicoin wallet, using the same
    /// chain set as the Core's own phrase import (`Chain::all()`).
    pub async fn create_wallet(
        &self,
        words: Vec<String>,
        password: Vec<u8>,
        name: String,
    ) -> Result<WalletRecord, BridgeError> {
        let keystore = Arc::clone(&self.inner);
        run_blocking(move || {
            let verification = Zeroizing::new(password.clone());
            let import = GemImportType::MulticoinPhrase {
                words,
                chains: Chain::all(),
            };
            let stored = keystore.create_store(import, password)?;

            // An entry for this phrase may already exist (created earlier with another
            // password). The Core then leaves it untouched, so make sure the password the user
            // just typed really opens it instead of silently using a different one.
            if !stored.created
                && !keystore.opens_with(stored.keystore_id.clone(), verification.to_vec())
            {
                return Err(BridgeError::Invalid(
                    "Wallet ini sudah ada di perangkat dengan password yang berbeda.".to_string(),
                ));
            }
            Ok(record_from_stored(stored, name))
        })
        .await
    }

    /// Validates a recovery phrase with the Core (word list and checksum) and returns the
    /// wallet id it would produce, without storing anything.
    pub async fn preview_wallet_id(&self, words: Vec<String>) -> Result<String, BridgeError> {
        let keystore = Arc::clone(&self.inner);
        run_blocking(move || {
            let preview = keystore.preview_import(GemImportType::MulticoinPhrase {
                words,
                chains: vec![Chain::Ethereum],
            })?;
            Ok(preview.wallet_id)
        })
        .await
    }

    /// Decrypts and returns the recovery phrase of a wallet.
    pub async fn export_phrase(
        &self,
        keystore_id: String,
        password: Vec<u8>,
    ) -> Result<Zeroizing<Vec<String>>, BridgeError> {
        let keystore = Arc::clone(&self.inner);
        run_blocking(move || {
            if !keystore.opens_with(keystore_id.clone(), password.clone()) {
                return Err(BridgeError::WrongPassword);
            }
            let words = keystore.export_recovery_phrase(keystore_id, password)?;
            Ok(Zeroizing::new(words))
        })
        .await
    }

    /// Re-encrypts a wallet with a new password.
    pub async fn change_password(
        &self,
        keystore_id: String,
        old_password: Vec<u8>,
        new_password: Vec<u8>,
    ) -> Result<(), BridgeError> {
        let keystore = Arc::clone(&self.inner);
        run_blocking(move || {
            if !keystore.opens_with(keystore_id.clone(), old_password.clone()) {
                return Err(BridgeError::WrongPassword);
            }
            keystore.change_password(keystore_id, old_password, new_password)?;
            Ok(())
        })
        .await
    }

    /// Signs a prepared transaction with `GemKeystore::sign` after checking the password.
    pub async fn sign(
        &self,
        keystore_id: String,
        password: Vec<u8>,
        chain: Chain,
        input: SignerInput,
    ) -> Result<Vec<GemSignedTransaction>, BridgeError> {
        let keystore = Arc::clone(&self.inner);
        run_blocking(move || {
            if !keystore.opens_with(keystore_id.clone(), password.clone()) {
                return Err(BridgeError::WrongPassword);
            }
            let signed = keystore.sign(keystore_id, chain, input, password)?;
            if signed.is_empty() {
                return Err(BridgeError::Core("no signed transactions".to_string()));
            }
            Ok(signed)
        })
        .await
    }

    /// Deletes the encrypted entry of a wallet after checking the password.
    pub async fn delete_wallet(
        &self,
        keystore_id: String,
        password: Vec<u8>,
    ) -> Result<(), BridgeError> {
        let keystore = Arc::clone(&self.inner);
        run_blocking(move || {
            if !keystore.opens_with(keystore_id.clone(), password) {
                return Err(BridgeError::WrongPassword);
            }
            keystore.delete(keystore_id)?;
            Ok(())
        })
        .await
    }
}
