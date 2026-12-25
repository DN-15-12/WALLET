//! Security settings: menu, recovery phrase, password change and wallet removal.

mod delete;
mod menu;
mod password;
mod phrase;

pub use delete::DeleteWallet;
pub use menu::Security;
pub use password::ChangePassword;
pub use phrase::ViewPhrase;
