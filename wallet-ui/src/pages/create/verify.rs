//! Step 2: prove the phrase was written down by picking the words in order.
//!
//! The shuffling and the ordering rules come from the Core (`GemVerifyPhraseSetup` /
//! `GemVerifyPhraseSession`); this page only renders the Core's view state.

use dioxus::prelude::*;
use gemstone::services::wallet::{GemVerifyPhraseSession, GemVerifyPhraseSetup};

use crate::components::{
    Button, ButtonVariant, Notice, NoticeKind, ScreenHeader, SeedGrid, Stepper, WordChip,
};
use crate::navigation::Route;
use crate::state::{AppState, ToastKind};

/// Everything the markup needs, derived from the Core's session.
struct VerifyView {
    /// One slot per word; filled once the word was picked correctly.
    slots: Vec<Option<String>>,
    /// Chips of the current group: (chip index, word, already picked).
    chips: Vec<(usize, String, bool)>,
    /// 1-based position of the word to pick next, `None` when finished.
    next_number: Option<usize>,
    is_complete: bool,
}

fn build_view(choices: &[String], session: &GemVerifyPhraseSession) -> VerifyView {
    let state = session.view_state();

    let slots = (0..choices.len())
        .map(|position| {
            session
                .picked
                .get(position)
                .and_then(|chip| choices.get(*chip))
                .cloned()
        })
        .collect();

    let chips = state
        .current_group
        .and_then(|group| state.groups.get(group))
        .map(|group| {
            group
                .iter()
                .map(|choice| {
                    let word = choices.get(choice.index).cloned().unwrap_or_default();
                    (choice.index, word, choice.is_picked)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    VerifyView {
        slots,
        chips,
        next_number: state.next_index.map(|index| index + 1),
        is_complete: state.is_complete,
    }
}

/// Applies a pick through the Core. A wrong pick leaves the session unchanged.
fn pick_word(app: AppState, mut session: Signal<Option<GemVerifyPhraseSession>>, chip: usize) {
    let current: Option<GemVerifyPhraseSession> = (*session.peek()).clone();
    let Some(current) = current else {
        return;
    };

    let next = current.on_pick(chip);
    if next.picked.len() == current.picked.len() {
        app.show_toast(ToastKind::Error, "Kata tidak sesuai urutan. Coba lagi.");
    } else {
        session.set(Some(next));
    }
}

#[component]
pub fn CreateVerify() -> Element {
    let app = use_context::<AppState>();
    let navigator = use_navigator();
    let draft = app.draft;
    let mut setup = use_signal(|| None::<GemVerifyPhraseSetup>);
    let mut session = use_signal(|| None::<GemVerifyPhraseSession>);

    // Build the verification session once from the draft phrase. Without a draft the
    // flow was not started properly, so go back to the start.
    use_effect(move || {
        if setup.peek().is_some() {
            return;
        }
        let words = draft.read().as_ref().map(|d| d.words().to_vec());
        match words {
            Some(words) => {
                let created = GemVerifyPhraseSetup::new(words);
                session.set(Some(created.session.clone()));
                setup.set(Some(created));
            }
            None => {
                let _ = navigator.replace(Route::ChooseOption {});
            }
        }
    });

    let view: Option<VerifyView> = {
        let setup = setup.read();
        let session = session.read();
        match (setup.as_ref(), session.as_ref()) {
            (Some(setup), Some(session)) => Some(build_view(&setup.choices, session)),
            _ => None,
        }
    };

    let (slots, chips, next_number, is_complete) = match view {
        Some(view) => (view.slots, view.chips, view.next_number, view.is_complete),
        None => (Vec::new(), Vec::new(), None, false),
    };

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Verifikasi" }
            Stepper { total: 3, current: 1 }

            div { class: "screen-body create-body",
                div { class: "create-copy",
                    h1 { class: "title-lg", "Verifikasi Seed Phrase" }
                    p { class: "text-dim",
                        "Pilih kata sesuai urutan seed phrase Anda untuk memastikan sudah tercatat."
                    }
                }

                SeedGrid { slots }

                if let Some(number) = next_number {
                    p { class: "verify-prompt",
                        "Pilih kata ke-"
                        strong { "{number}" }
                    }
                    div { class: "chip-row",
                        for (chip, word, picked) in chips {
                            WordChip {
                                key: "{chip}",
                                label: word,
                                picked,
                                onclick: move |_| pick_word(app, session, chip),
                            }
                        }
                    }
                } else if is_complete {
                    Notice {
                        kind: NoticeKind::Info,
                        text: "Semua kata sudah benar. Lanjutkan untuk membuat password.",
                    }
                }
            }

            div { class: "screen-footer",
                Button {
                    label: "Lanjutkan",
                    disabled: !is_complete,
                    onclick: move |_| {
                        let _ = navigator.push(Route::SetPassword {});
                    },
                }
                Button {
                    label: "Lihat Seed Phrase Lagi",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| navigator.go_back(),
                }
            }
        }
    }
}
