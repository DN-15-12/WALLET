//! Choose the wallet password and write the encrypted wallet to the keystore.
//!
//! Shared by the create flow (step 3 of 3) and the import flow (step 2 of 2).

use dioxus::prelude::*;
use dioxus::router::Navigator;

use crate::components::{Button, Notice, NoticeKind, PasswordField, ScreenHeader, Stepper};
use crate::core_bridge::KeystoreHandle;
use crate::navigation::Route;
use crate::state::{AppState, WalletOrigin};
use crate::validation::{MIN_PASSWORD_LEN, check_password};

/// Validates the input, creates the wallet in the background and registers it.
fn submit(
    app: AppState,
    navigator: Navigator,
    mut password: Signal<String>,
    mut confirmation: Signal<String>,
    mut busy: Signal<bool>,
    mut error: Signal<Option<String>>,
) {
    if *busy.peek() {
        return;
    }

    let secret = password.peek().clone();
    let repeated = confirmation.peek().clone();
    if let Err(issue) = check_password(&secret, &repeated) {
        error.set(Some(issue.message().to_string()));
        return;
    }

    let words = app.draft.peek().as_ref().map(|d| d.words().to_vec());
    let keystore: Option<KeystoreHandle> = (*app.keystore.peek()).clone();
    let (Some(words), Some(keystore)) = (words, keystore) else {
        error.set(Some(
            "Sesi pembuatan wallet tidak ditemukan. Mulai ulang dari awal.".to_string(),
        ));
        return;
    };
    let name = app.registry.peek().next_wallet_name();

    error.set(None);
    busy.set(true);

    spawn(async move {
        let mut added = app.added;
        match keystore
            .create_wallet(words, secret.into_bytes(), name)
            .await
        {
            Ok(record) => {
                if let Err(failure) = app.register_wallet(record.clone()) {
                    busy.set(false);
                    error.set(Some(format!(
                        "Wallet dibuat, tetapi daftar wallet tidak dapat disimpan. {}",
                        failure.describe()
                    )));
                    return;
                }
                password.set(String::new());
                confirmation.set(String::new());
                // Publish the result before dropping the phrase so the redirect guard of this
                // page never sees an empty flow.
                added.set(Some(record));
                app.discard_draft();
                let _ = navigator.replace(Route::SetupDone {});
            }
            Err(failure) => {
                busy.set(false);
                error.set(Some(failure.describe()));
            }
        }
    });
}

#[component]
pub fn SetPassword() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();
    let draft = app.draft;
    let added = app.added;

    let password = use_signal(String::new);
    let confirmation = use_signal(String::new);
    let busy = use_signal(|| false);
    let error = use_signal(|| None::<String>);

    // Without a phrase the flow was not started properly (unless it just finished).
    use_effect(move || {
        if draft.read().is_none() && added.peek().is_none() {
            let _ = navigator.replace(Route::ChooseOption {});
        }
    });

    let imported = draft
        .read()
        .as_ref()
        .is_some_and(|d| d.origin() == WalletOrigin::Imported);
    let total_steps = if imported { 2 } else { 3 };

    let is_busy = *busy.read();
    let error_text: Option<String> = (*error.read()).clone();
    let can_submit = !password.read().is_empty() && !confirmation.read().is_empty();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Buat Password" }
            Stepper { total: total_steps, current: total_steps - 1 }

            div { class: "screen-body create-body",
                div { class: "create-copy",
                    h1 { class: "title-lg", "Lindungi Wallet Anda" }
                    p { class: "text-dim",
                        "Password ini mengenkripsi wallet di perangkat dan diminta saat melihat seed phrase atau mengubah pengaturan keamanan."
                    }
                }

                div { class: "field-group",
                    PasswordField {
                        label: "Password",
                        value: password,
                        placeholder: "Minimal {MIN_PASSWORD_LEN} karakter",
                    }
                    PasswordField {
                        label: "Ulangi Password",
                        value: confirmation,
                        placeholder: "Ketik ulang password",
                    }
                }

                if let Some(message) = error_text {
                    Notice { kind: NoticeKind::Danger, text: message }
                }

                Notice {
                    kind: NoticeKind::Warning,
                    text: "Password tidak dapat dipulihkan. Jika lupa, wallet hanya bisa dipulihkan dengan seed phrase.",
                }
            }

            div { class: "screen-footer",
                Button {
                    label: if imported { "Impor Wallet" } else { "Buat Wallet" },
                    loading: is_busy,
                    disabled: !can_submit,
                    onclick: move |_| submit(app, navigator, password, confirmation, busy, error),
                }
            }
        }
    }
}
