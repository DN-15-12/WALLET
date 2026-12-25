//! Input validation rules for the wallet password.

/// Minimum number of characters of the wallet password.
pub const MIN_PASSWORD_LEN: usize = 8;

/// Why a password was rejected.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PasswordIssue {
    TooShort,
    Mismatch,
}

impl PasswordIssue {
    /// User facing explanation (Indonesian).
    pub fn message(self) -> &'static str {
        match self {
            Self::TooShort => "Password minimal 8 karakter.",
            Self::Mismatch => "Konfirmasi password tidak sama.",
        }
    }
}

/// Checks the password and its confirmation.
pub fn check_password(password: &str, confirmation: &str) -> Result<(), PasswordIssue> {
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(PasswordIssue::TooShort);
    }
    if password != confirmation {
        return Err(PasswordIssue::Mismatch);
    }
    Ok(())
}
