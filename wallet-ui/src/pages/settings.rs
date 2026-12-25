//! Settings tab.

use dioxus::prelude::*;

use crate::components::{IconName, LogoMark, SettingsRow};
use crate::navigation::Route;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[component]
pub fn Settings() -> Element {
    let navigator = use_navigator();

    rsx! {
        main { class: "screen",
            h1 { class: "title-lg tab-title", "Pengaturan" }

            section { class: "profile-card",
                LogoMark { size: 56 }
                div { class: "profile-text",
                    strong { "DNWALLET" }
                    span { "v{VERSION}" }
                }
            }

            section { class: "settings-list",
                SettingsRow {
                    icon: IconName::Lock,
                    title: "Keamanan",
                    subtitle: "Seed phrase dan password",
                    onclick: move |_| {
                        let _ = navigator.push(Route::Security {});
                    },
                }
                SettingsRow {
                    icon: IconName::Globe,
                    title: "Jaringan",
                    subtitle: "Jaringan yang didukung dan node RPC",
                    onclick: move |_| {
                        let _ = navigator.push(Route::Networks {});
                    },
                }
                SettingsRow {
                    icon: IconName::Sun,
                    title: "Tampilan",
                    subtitle: "Tema, mata uang, dan privasi",
                    onclick: move |_| {
                        let _ = navigator.push(Route::Appearance {});
                    },
                }
                SettingsRow {
                    icon: IconName::Info,
                    title: "Tentang Aplikasi",
                    onclick: move |_| {
                        let _ = navigator.push(Route::About {});
                    },
                }
            }

            section { class: "settings-list settings-danger",
                SettingsRow {
                    icon: IconName::Trash,
                    title: "Hapus Wallet dari Perangkat",
                    subtitle: "Wallet hanya bisa dipulihkan dengan seed phrase",
                    danger: true,
                    onclick: move |_| {
                        let _ = navigator.push(Route::DeleteWallet {});
                    },
                }
            }
        }
    }
}
