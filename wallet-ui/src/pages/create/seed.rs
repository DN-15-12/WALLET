//! Step 1: show the freshly generated recovery phrase.

use dioxus::prelude::*;

use crate::clipboard::copy_to_clipboard;
use crate::components::{
    Button, ButtonVariant, IconName, Illustration, IllustrationKind, Notice, NoticeKind,
    ScreenHeader, SeedGrid, Spinner, Stepper,
};
use crate::core_bridge::generate_phrase;
use crate::navigation::Route;
use crate::state::{AppState, ToastKind, WalletDraft, WalletOrigin};

#[component]
pub fn CreateSeed() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();
    let mut draft = app.draft;
    let mut failure = use_signal(|| None::<String>);

    // Generate the phrase once. Coming back from the next step reuses the existing draft,
    // so the user always sees the same words until the flow is restarted.
    use_effect(move || {
        if draft.peek().is_some() {
            return;
        }
        match generate_phrase() {
            Ok(words) => draft.set(Some(WalletDraft::new(words, WalletOrigin::Created))),
            Err(error) => failure.set(Some(error.describe())),
        }
    });

    let words: Option<Vec<String>> = draft.read().as_ref().map(|d| d.words().to_vec());
    let has_words = words.is_some();
    let slots: Vec<Option<String>> = words.unwrap_or_default().into_iter().map(Some).collect();
    let failure_text: Option<String> = (*failure.read()).clone();

    let phrase_view = if let Some(error) = failure_text {
        rsx! {
            Notice {
                kind: NoticeKind::Danger,
                text: "Seed phrase tidak dapat dibuat: {error}",
            }
        }
    } else if has_words {
        rsx! {
            SeedGrid { slots }
        }
    } else {
        rsx! {
            div { class: "create-loading",
                Spinner { size: 28 }
            }
        }
    };

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Wallet Baru" }
            Stepper { total: 3, current: 0 }

            div { class: "screen-body create-body",
                Illustration { kind: IllustrationKind::Shield }
                div { class: "create-copy",
                    h1 { class: "title-lg", "Seed Phrase Anda" }
                    p { class: "text-dim",
                        "Simpan 12 kata ini dengan aman. Jangan pernah membagikannya kepada siapa pun."
                    }
                }
                {phrase_view}
                Notice {
                    kind: NoticeKind::Warning,
                    text: "Siapa pun yang memiliki seed phrase ini dapat mengambil seluruh aset Anda.",
                }
            }

            div { class: "screen-footer",
                Button {
                    label: "Salin Seed Phrase",
                    leading: IconName::Copy,
                    disabled: !has_words,
                    onclick: move |_| {
                        let phrase = draft.peek().as_ref().map(|d| d.words().join(" "));
                        if let Some(phrase) = phrase {
                            spawn(async move {
                                if copy_to_clipboard(&phrase).await {
                                    app.show_toast(
                                        ToastKind::Success,
                                        "Seed phrase disalin. Hapus dari clipboard setelah digunakan.",
                                    );
                                } else {
                                    app.show_toast(
                                        ToastKind::Error,
                                        "Gagal menyalin. Catat seed phrase secara manual.",
                                    );
                                }
                            });
                        }
                    },
                }
                Button {
                    label: "Lanjutkan",
                    variant: ButtonVariant::Outline,
                    disabled: !has_words,
                    onclick: move |_| {
                        let _ = navigator.push(Route::CreateVerify {});
                    },
                }
            }
        }
    }
}
