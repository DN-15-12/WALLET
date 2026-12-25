//! Import a wallet from an existing recovery phrase (step 1 of 2).

use dioxus::prelude::*;
use dioxus::router::Navigator;
use zeroize::Zeroizing;

use crate::components::{
    Button, Notice, NoticeKind, PhraseInput, ScreenHeader, Stepper,
};
use crate::core_bridge::KeystoreHandle;
use crate::navigation::Route;
use crate::state::{AppState, WalletDraft, WalletOrigin};

/// Phrase lengths allowed by BIP-39.
const VALID_WORD_COUNTS: [usize; 5] = [12, 15, 18, 21, 24];

/// Checks the phrase with the Core and continues to the password step.
fn submit(
    app: AppState,
    navigator: Navigator,
    mut phrase: Signal<String>,
    mut busy: Signal<bool>,
    mut error: Signal<Option<String>>,
) {
    if *busy.peek() {
        return;
    }

    let words: Vec<String> = phrase
        .peek()
        .split_whitespace()
        .map(str::to_lowercase)
        .collect();
    if !VALID_WORD_COUNTS.contains(&words.len()) {
        error.set(Some(format!(
            "Seed phrase harus 12, 15, 18, 21, atau 24 kata (saat ini {} kata).",
            words.len()
        )));
        return;
    }

    let keystore: Option<KeystoreHandle> = (*app.keystore.peek()).clone();
    let Some(keystore) = keystore else {
        error.set(Some("Penyimpanan belum siap. Coba lagi sebentar lagi.".to_string()));
        return;
    };

    error.set(None);
    busy.set(true);

    spawn(async move {
        match keystore.preview_wallet_id(words.clone()).await {
            Ok(wallet_id) => {
                if app.registry.peek().contains(&wallet_id) {
                    busy.set(false);
                    error.set(Some("Wallet ini sudah ada di perangkat.".to_string()));
                    return;
                }
                let mut draft = app.draft;
                draft.set(Some(WalletDraft::new(
                    Zeroizing::new(words),
                    WalletOrigin::Imported,
                )));
                phrase.set(String::new());
                busy.set(false);
                let _ = navigator.push(Route::SetPassword {});
            }
            Err(failure) => {
                busy.set(false);
                error.set(Some(format!(
                    "Seed phrase tidak valid. {}",
                    failure.detail()
                )));
            }
        }
    });
}

#[component]
pub fn ImportPhrase() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    let phrase = use_signal(String::new);
    let busy = use_signal(|| false);
    let error = use_signal(|| None::<String>);

    let is_busy = *busy.read();
    let error_text: Option<String> = (*error.read()).clone();
    let can_submit = !phrase.read().trim().is_empty();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Impor Wallet" }
            Stepper { total: 2, current: 0 }

            div { class: "screen-body create-body",
                div { class: "create-copy",
                    h1 { class: "title-lg", "Masukkan Seed Phrase" }
                    p { class: "text-dim",
                        "Ketik atau tempel seed phrase wallet Anda. Pisahkan setiap kata dengan spasi."
                    }
                }

                PhraseInput { value: phrase }

                if let Some(message) = error_text {
                    Notice { kind: NoticeKind::Danger, text: message }
                }

                Notice {
                    kind: NoticeKind::Warning,
                    text: "Hanya masukkan seed phrase di perangkat yang Anda percaya. Jangan pernah membagikannya.",
                }
            }

            div { class: "screen-footer",
                Button {
                    label: "Lanjutkan",
                    loading: is_busy,
                    disabled: !can_submit,
                    onclick: move |_| submit(app, navigator, phrase, busy, error),
                }
            }
        }
    }
}
