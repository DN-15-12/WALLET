//! Persistent, non-secret data of this device: the wallet registry, app settings and the
//! activity log.
//!
//! Secrets live exclusively in the Core's encrypted keystore. Everything here is safe to show
//! without asking for the password: wallet names, public addresses, preferences and the list
//! of transactions this app has sent.

use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;

use primitives::Chain;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::core_bridge::TrackedAsset;
use crate::platform::{self, PlatformError};

const REGISTRY_FILE: &str = "wallets.json";
const SETTINGS_FILE: &str = "settings.json";
const ACTIVITY_FILE: &str = "activity.json";
/// Oldest entries are dropped beyond this many.
const MAX_ACTIVITIES: usize = 200;

/// Public address of a wallet on one chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalletAccount {
    pub chain: Chain,
    pub address: String,
    #[serde(default)]
    pub derivation_path: String,
}

/// A wallet known to this installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalletRecord {
    /// Core wallet id (deterministic from the recovery phrase).
    pub wallet_id: String,
    /// Identifier of the encrypted entry in the Core keystore.
    pub keystore_id: String,
    /// Display name chosen by the app.
    pub name: String,
    /// One account per derived chain.
    pub accounts: Vec<WalletAccount>,
}

impl WalletRecord {
    /// Address of this wallet on `chain`, when one was derived.
    pub fn address(&self, chain: Chain) -> Option<&str> {
        self.accounts
            .iter()
            .find(|account| account.chain == chain)
            .map(|account| account.address.as_str())
    }
}

/// All wallets plus which one is active.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registry {
    pub wallets: Vec<WalletRecord>,
    #[serde(default)]
    pub active_wallet_id: Option<String>,
}

impl Registry {
    pub fn is_empty(&self) -> bool {
        self.wallets.is_empty()
    }

    /// The active wallet, falling back to the first one.
    pub fn active(&self) -> Option<&WalletRecord> {
        self.active_wallet_id
            .as_deref()
            .and_then(|id| self.wallets.iter().find(|wallet| wallet.wallet_id == id))
            .or_else(|| self.wallets.first())
    }

    pub fn contains(&self, wallet_id: &str) -> bool {
        self.wallets.iter().any(|wallet| wallet.wallet_id == wallet_id)
    }

    /// Name for the next wallet ("Wallet 1", "Wallet 2", ...).
    pub fn next_wallet_name(&self) -> String {
        format!("Wallet {}", self.wallets.len() + 1)
    }

    /// Adds (or replaces) a wallet and makes it the active one.
    pub fn add(&mut self, record: WalletRecord) {
        self.active_wallet_id = Some(record.wallet_id.clone());
        match self.wallets.iter_mut().find(|wallet| wallet.wallet_id == record.wallet_id) {
            Some(existing) => *existing = record,
            None => self.wallets.push(record),
        }
    }

    /// Removes a wallet. When it was the active one, the first remaining wallet becomes active.
    pub fn remove(&mut self, wallet_id: &str) {
        self.wallets.retain(|wallet| wallet.wallet_id != wallet_id);
        if self.active_wallet_id.as_deref() == Some(wallet_id) {
            self.active_wallet_id = self.wallets.first().map(|wallet| wallet.wallet_id.clone());
        }
    }

    /// Makes `wallet_id` active. Returns `false` when no such wallet exists.
    pub fn set_active(&mut self, wallet_id: &str) -> bool {
        if self.contains(wallet_id) {
            self.active_wallet_id = Some(wallet_id.to_string());
            true
        } else {
            false
        }
    }
}

/// Failure while reading or writing the registry.
#[derive(Debug)]
pub enum StorageError {
    Platform(PlatformError),
    Io(io::Error),
    Format(serde_json::Error),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Platform(error) => write!(f, "{error}"),
            Self::Io(error) => write!(f, "{error}"),
            Self::Format(error) => write!(f, "wallet registry is not valid JSON: {error}"),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<PlatformError> for StorageError {
    fn from(error: PlatformError) -> Self {
        Self::Platform(error)
    }
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for StorageError {
    fn from(error: serde_json::Error) -> Self {
        Self::Format(error)
    }
}

fn data_path(file: &str) -> Result<PathBuf, StorageError> {
    Ok(platform::app_data_dir()?.join(file))
}

/// Reads a JSON file. A missing file yields the default value.
fn load_json<T: DeserializeOwned + Default>(file: &str) -> Result<T, StorageError> {
    match fs::read(data_path(file)?) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(T::default()),
        Err(error) => Err(error.into()),
    }
}

/// Writes a JSON file atomically (temporary file, then rename).
fn save_json<T: Serialize + ?Sized>(file: &str, value: &T) -> Result<(), StorageError> {
    let path = data_path(file)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, serde_json::to_vec_pretty(value)?)?;
    fs::rename(&temporary, &path)?;
    Ok(())
}

/// Loads the registry. A missing file is an empty registry.
pub fn load() -> Result<Registry, StorageError> {
    load_json(REGISTRY_FILE)
}

/// Saves the registry.
pub fn save(registry: &Registry) -> Result<(), StorageError> {
    save_json(REGISTRY_FILE, registry)
}

// ---- Settings ------------------------------------------------------------------------------

/// Colour theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

fn default_currency() -> String {
    "USD".to_string()
}

/// Display preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub theme: ThemeMode,
    /// ISO currency code used for fiat values.
    #[serde(default = "default_currency")]
    pub currency: String,
    #[serde(default)]
    pub hide_balances: bool,
    /// Assets listed on the home screen; `None` means the built-in default list.
    #[serde(default)]
    pub watchlist: Option<Vec<TrackedAsset>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::default(),
            currency: default_currency(),
            hide_balances: false,
            watchlist: None,
        }
    }
}

pub fn load_settings() -> Result<Settings, StorageError> {
    load_json(SETTINGS_FILE)
}

pub fn save_settings(settings: &Settings) -> Result<(), StorageError> {
    save_json(SETTINGS_FILE, settings)
}

// ---- Activity ------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivityKind {
    Sent,
    Swap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivityStatus {
    Pending,
    Confirmed,
    Failed,
}

/// A transaction this app broadcast.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Activity {
    /// Unix time in seconds.
    pub created_at: u64,
    pub wallet_id: String,
    pub kind: ActivityKind,
    pub chain: Chain,
    /// Human readable amount, e.g. `0.5 ETH` or `10 USDT → 0.003 ETH`.
    pub summary: String,
    pub recipient: String,
    pub hash: String,
    pub status: ActivityStatus,
    pub read: bool,
}

pub fn load_activities() -> Result<Vec<Activity>, StorageError> {
    load_json(ACTIVITY_FILE)
}

/// Saves the newest [`MAX_ACTIVITIES`] entries (the list is ordered newest first).
pub fn save_activities(activities: &[Activity]) -> Result<(), StorageError> {
    let kept = &activities[..activities.len().min(MAX_ACTIVITIES)];
    save_json(ACTIVITY_FILE, kept)
}
