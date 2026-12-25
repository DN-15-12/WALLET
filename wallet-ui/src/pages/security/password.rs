//! Change the wallet password.

use dioxus::prelude::*;
use dioxus::router::Navigator;

use crate::components::{Button, Notice, NoticeKind, PasswordField, ScreenHeader};
use crate::core_bridge::KeystoreHandle;
use crate::state::{AppState, ToastKind};
use crate::validation::{MIN_PASSWORD_LEN, check_password};

/// Validates the input and re-encrypts the active wallet with the new password.
fn submit(
    app: AppState,
    navigator: Navigator,
    mut current: Signal<String>,
    mut next: Signal<String>,
    mut confirmation: Signal<String>,
    mut busy: Signal<bool>,
    mut error: Signal<Option<String>>,
) {
    if *busy.peek() {
        return;
    }

    let old_secret = current.peek().clone();
    let new_secret = next.peek().clone();
    let repeated = confirmation.peek().clone();

    if old_secret.is_empty() {
        error.set(Some("Masukkan password saat ini.".to_string()));
        return;
    }
    if let Err(issue) = check_password(&new_secret, &repeated) {
        error.set(Some(issue.message().to_string()));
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
            .change_password(
                wallet.keystore_id,
                old_secret.into_bytes(),
                new_secret.into_bytes(),
            )
            .await
        {
            Ok(()) => {
                current.set(String::new());
                next.set(String::new());
                confirmation.set(String::new());
                busy.set(false);
                app.show_toast(ToastKind::Success, "Password berhasil diubah.");
                navigator.go_back();
            }
            Err(failure) => {
                busy.set(false);
                error.set(Some(failure.describe()));
            }
        }
    });
}

#[component]
pub fn ChangePassword() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    let current = use_signal(String::new);
    let next = use_signal(String::new);
    let confirmation = use_signal(String::new);
    let busy = use_signal(|| false);
    let error = use_signal(|| None::<String>);

    let is_busy = *busy.read();
    let error_text: Option<String> = (*error.read()).clone();
    let can_submit =
        !current.read().is_empty() && !next.read().is_empty() && !confirmation.read().is_empty();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Ubah Password" }

            div { class: "screen-body create-body",
                div { class: "field-group",
                    PasswordField { label: "Password Saat Ini", value: current }
                    PasswordField {
                        label: "Password Baru",
                        value: next,
                        placeholder: "Minimal {MIN_PASSWORD_LEN} karakter",
                    }
                    PasswordField { label: "Ulangi Password Baru", value: confirmation }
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
                    label: "Simpan Password Baru",
                    loading: is_busy,
                    disabled: !can_submit,
                    onclick: move |_| {
                        submit(app, navigator, current, next, confirmation, busy, error)
                    },
                }
            }
        }
    }
}
