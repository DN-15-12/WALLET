//! Remove the active wallet from this device.

use dioxus::prelude::*;
use dioxus::router::Navigator;

use crate::components::{
    Button, ButtonVariant, IconName, Notice, NoticeKind, PasswordField, ScreenHeader,
};
use crate::core_bridge::KeystoreHandle;
use crate::navigation::Route;
use crate::state::{AppState, ToastKind};

/// Verifies the password, deletes the encrypted wallet and updates the registry.
fn remove_wallet(
    app: AppState,
    navigator: Navigator,
    mut password: Signal<String>,
    mut busy: Signal<bool>,
    mut error: Signal<Option<String>>,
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
            .delete_wallet(wallet.keystore_id.clone(), secret.into_bytes())
            .await
        {
            Ok(()) => {
                password.set(String::new());
                if let Err(failure) = app.unregister_wallet(&wallet.wallet_id) {
                    busy.set(false);
                    error.set(Some(format!(
                        "Wallet dihapus dari penyimpanan aman, tetapi daftar wallet tidak dapat diperbarui. {}",
                        failure.describe()
                    )));
                    return;
                }
                app.show_toast(ToastKind::Success, "Wallet dihapus dari perangkat.");
                let destination = if app.registry.peek().is_empty() {
                    Route::Welcome {}
                } else {
                    Route::Home {}
                };
                let _ = navigator.replace(destination);
            }
            Err(failure) => {
                busy.set(false);
                error.set(Some(failure.describe()));
            }
        }
    });
}

#[component]
pub fn DeleteWallet() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();

    let password = use_signal(String::new);
    let busy = use_signal(|| false);
    let error = use_signal(|| None::<String>);

    let wallet_name = app
        .registry
        .read()
        .active()
        .map(|wallet| wallet.name.clone())
        .unwrap_or_default();
    let is_busy = *busy.read();
    let error_text: Option<String> = (*error.read()).clone();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Hapus Wallet" }

            div { class: "screen-body create-body",
                div { class: "create-copy",
                    h1 { class: "title-lg", "Hapus \"{wallet_name}\"?" }
                    p { class: "text-dim",
                        "Wallet akan dihapus dari perangkat ini. Aset tidak ikut hilang, tetapi hanya bisa diakses kembali dengan seed phrase."
                    }
                }

                Notice {
                    kind: NoticeKind::Danger,
                    text: "Pastikan seed phrase sudah Anda catat. Tanpa seed phrase, aset tidak dapat dipulihkan.",
                }

                PasswordField { label: "Password", value: password }

                if let Some(message) = error_text {
                    Notice { kind: NoticeKind::Danger, text: message }
                }
            }

            div { class: "screen-footer",
                Button {
                    label: "Hapus Wallet",
                    variant: ButtonVariant::Danger,
                    leading: IconName::Trash,
                    loading: is_busy,
                    disabled: password.read().is_empty(),
                    onclick: move |_| remove_wallet(app, navigator, password, busy, error),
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
