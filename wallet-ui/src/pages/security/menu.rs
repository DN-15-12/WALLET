//! Security menu.

use dioxus::prelude::*;

use crate::components::{IconName, Notice, NoticeKind, ScreenHeader, SettingsRow};
use crate::navigation::Route;

#[component]
pub fn Security() -> Element {
    let navigator = use_navigator();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Keamanan" }

            section { class: "settings-list",
                SettingsRow {
                    icon: IconName::Key,
                    title: "Lihat Seed Phrase",
                    subtitle: "Memerlukan password wallet",
                    onclick: move |_| {
                        let _ = navigator.push(Route::ViewPhrase {});
                    },
                }
                SettingsRow {
                    icon: IconName::Lock,
                    title: "Ubah Password",
                    subtitle: "Enkripsi ulang wallet dengan password baru",
                    onclick: move |_| {
                        let _ = navigator.push(Route::ChangePassword {});
                    },
                }
            }

            Notice {
                kind: NoticeKind::Info,
                text: "Seed phrase dan password diproses di perangkat ini dan tidak dikirim ke jaringan oleh aplikasi.",
            }
        }
    }
}
