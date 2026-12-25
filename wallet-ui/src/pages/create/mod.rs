//! Create-wallet flow: seed phrase → verification. The password and completion steps are
//! shared with the import flow and live in `setup`.

mod seed;
mod verify;

pub use seed::CreateSeed;
pub use verify::CreateVerify;
