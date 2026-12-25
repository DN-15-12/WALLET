//! Show the recovery phrase of the active wallet after confirming the password.

use dioxus::prelude::*;
use zeroize::Zeroizing;

use crate::components::{
    Button, ButtonVariant, Notice, NoticeKind, PasswordField, ScreenHeader, SeedGrid,
};
use crate::core_bridge::KeystoreHandle;
use crate::state::AppState;

type Phrase = Zeroizing<Vec<String>>;

/// Decrypts the phrase in the background and stores it in `phrase`.
fn reveal(
    app: AppState,
    mut password: Signal<String>,
    mut busy: Signal<bool>,
    mut error: Signal<Option<String>>,
    mut phrase: Signal<Option<Phrase>>,
) {
    if *busy.peek() {
        return;
    }

    let secret = password.peek().clone();
    if secret.is_empty() {
        error.set(Some("Masukkan password wallet.".to_string()));
        return;
    }

    let wallet = app.registry.peek().active().cloned();
    let keystore: Option<KeystoreHandle> = (*app.keystore.peek()).clone();
    let (Some(wallet), Some(keystore)) = (wallet, keystore) else {
        error.set(Some("Wallet tidak ditemukan.".to_string()));
        return;
    };

    error.set(None);
    busy.set(true);

    spawn(async move {
        match keystore
            .export_phrase(wallet.keystore_id, secret.into_bytes())
            .await
        {
            Ok(words) => {
                password.set(String::new());
                phrase.set(Some(words));
            }
            Err(failure) => error.set(Some(failure.describe())),
        }
        busy.set(false);
    });
}

#[component]
pub fn ViewPhrase() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    let password = use_signal(String::new);
    let busy = use_signal(|| false);
    let error = use_signal(|| None::<String>);
    let mut phrase = use_signal(|| None::<Phrase>);

    let words: Option<Vec<String>> = phrase.read().as_ref().map(|value| value.to_vec());
    let is_busy = *busy.read();
    let error_text: Option<String> = (*error.read()).clone();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Seed Phrase" }

            if let Some(words) = words {
                div { class: "screen-body create-body",
                    div { class: "create-copy",
                        h1 { class: "title-lg", "Seed Phrase Anda" }
                        p { class: "text-dim",
                            "Catat kata-kata ini sesuai urutan dan simpan di tempat yang aman."
                        }
                    }
                    SeedGrid { slots: words.into_iter().map(Some).collect::<Vec<_>>() }
                    Notice {
                        kind: NoticeKind::Warning,
                        text: "Jangan menangkap layar atau membagikan kata-kata ini kepada siapa pun.",
                    }
                }
                div { class: "screen-footer",
                    Button {
                        label: "Sembunyikan",
                        onclick: move |_| phrase.set(None),
                    }
                }
            } else {
                div { class: "screen-body create-body",
                    div { class: "create-copy",
                        h1 { class: "title-lg", "Konfirmasi Password" }
                        p { class: "text-dim",
                            "Masukkan password wallet untuk menampilkan seed phrase."
                        }
                    }
                    PasswordField { label: "Password", value: password }
                    if let Some(message) = error_text {
                        Notice { kind: NoticeKind::Danger, text: message }
                    }
                }
                div { class: "screen-footer",
                    Button {
                        label: "Tampilkan Seed Phrase",
                        loading: is_busy,
                        disabled: password.read().is_empty(),
                        onclick: move |_| reveal(app, password, busy, error, phrase),
                    }
                    Button {
                        label: "Batal",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| navigator.go_back(),
                    }
                }
            }
        }
    }
}
