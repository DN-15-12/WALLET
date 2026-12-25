//! Error type shared by the Core bridge.

use std::fmt;

use gem_keystore::KeystoreError;
use gemstone::GemstoneError;

use crate::platform::PlatformError;
use crate::storage::StorageError;

/// Failure while talking to the platform, the storage or GemWallet Core.
#[derive(Debug, Clone, PartialEq)]
pub enum BridgeError {
    /// The platform could not provide a storage location.
    Platform(PlatformError),
    /// The wallet registry could not be read or written.
    Storage(String),
    /// GemWallet Core returned an error.
    Core(String),
    /// A network request failed.
    Network(String),
    /// The password does not open the wallet.
    WrongPassword,
    /// The input cannot be used; the message is meant for the user (Indonesian).
    Invalid(String),
}

impl BridgeError {
    /// Short, user facing message (Indonesian, matching the app language).
    pub fn user_message(&self) -> String {
        match self {
            Self::Platform(_) => "Penyimpanan aman perangkat tidak dapat disiapkan.".to_string(),
            Self::Storage(_) => "Data wallet tidak dapat dibaca atau disimpan.".to_string(),
            Self::Core(_) => "Modul keamanan wallet mengalami kesalahan.".to_string(),
            Self::Network(_) => "Jaringan tidak dapat dihubungi.".to_string(),
            Self::WrongPassword => "Password salah.".to_string(),
            Self::Invalid(message) => message.clone(),
        }
    }

    /// Message for an error banner: the user message, plus the technical detail for failures
    /// the user cannot fix by changing the input.
    pub fn describe(&self) -> String {
        match self {
            Self::Invalid(_) | Self::WrongPassword => self.user_message(),
            _ => format!("{} ({})", self.user_message(), self.detail()),
        }
    }

    /// Technical detail for diagnostics. Never contains secrets: only storage path
    /// problems and Core error descriptions are reported.
    pub fn detail(&self) -> String {
        match self {
            Self::Platform(error) => error.to_string(),
            Self::Storage(message) | Self::Core(message) | Self::Network(message) => message.clone(),
            Self::WrongPassword => "password rejected by the keystore".to_string(),
            Self::Invalid(message) => message.clone(),
        }
    }
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.detail())
    }
}

impl std::error::Error for BridgeError {}

impl From<PlatformError> for BridgeError {
    fn from(error: PlatformError) -> Self {
        Self::Platform(error)
    }
}

impl From<StorageError> for BridgeError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error.to_string())
    }
}

impl From<GemstoneError> for BridgeError {
    fn from(error: GemstoneError) -> Self {
        Self::Core(error.to_string())
    }
}

impl From<KeystoreError> for BridgeError {
    fn from(error: KeystoreError) -> Self {
        Self::Core(error.to_string())
    }
}
