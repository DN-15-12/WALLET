DOMPET (DnWallet)

DnWallet is an open-source, non-custodial cryptocurrency wallet project built with Rust and Dioxus.

The project aims to provide a simple, secure, and user-friendly interface for managing cryptocurrency assets while keeping wallet ownership and control in the hands of the user.

«Project Status: Under Development»

DnWallet is currently under active development. Features, architecture, and platform support may change as the project evolves.

Overview

DnWallet is designed around a non-custodial architecture, meaning users retain control of their wallet credentials and private keys.

The project uses Rust for its core functionality and Dioxus for building a cross-platform user interface.

Technology Stack

Technology| Purpose
Rust| Core application logic
Dioxus| User interface
GemWallet Core| Wallet functionality
Cargo| Dependency and build management
GitHub Actions| Automated build workflow

Supported Platforms

Planned platform support:

- Android
- Windows
- Linux

Platform availability and compatibility are still being developed and tested.

Current Development

The project is currently focused on:

- Wallet application architecture
- Dioxus user interface
- Integration with GemWallet Core
- Android build configuration
- Cross-platform compatibility

Planned Features

- Create a new wallet
- Import an existing wallet
- Wallet balance display
- Cryptocurrency asset management
- Token support
- Transaction history
- Network and account management
- Wallet security settings

These features are planned and may not yet be implemented.

Repository Structure

DN-15-12/
├── .github/
│   └── workflows/
├── core/
├── wallet-ui/
├── Cargo.toml
└── LICENSE

Building

Make sure you have Rust and Cargo installed.

Clone the repository:

git clone https://github.com/DN-15-12/DOMPET.git
cd DOMPET

Build the project:

cargo build

Build and run instructions may change as development progresses.

Security

DnWallet is intended to be a non-custodial wallet.

However, this project is still under development and has not necessarily undergone an independent security audit.

Do not use it to store significant cryptocurrency funds or production private keys.

License

This project is licensed under the MIT License.

See the "LICENSE" (LICENSE) file for details.

Contributing

Contributions, suggestions, and bug reports are welcome.

Please open an issue before making major changes so that proposed improvements can be discussed.

---

DnWallet — Your Wallet, Your Control.
