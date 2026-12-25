//! Welcome screen: a short three-step introduction before choosing how to get a wallet.

use dioxus::prelude::*;

use crate::components::{Button, ButtonVariant, IconName, Illustration, IllustrationKind};
use crate::navigation::Route;

struct Slide {
    illustration: IllustrationKind,
    title: &'static str,
    body: &'static str,
    label: &'static str,
}

static SLIDES: [Slide; 3] = [
    Slide {
        illustration: IllustrationKind::Wallet,
        title: "Selamat Datang di DNWALLET",
        body: "Wallet crypto non-custodial yang aman, cepat dan mudah.",
        label: "Perkenalan 1 dari 3",
    },
    Slide {
        illustration: IllustrationKind::Shield,
        title: "Kunci Ada di Tangan Anda",
        body: "Kunci wallet disimpan terenkripsi di perangkat ini. Hanya Anda yang memegang kendali.",
        label: "Perkenalan 2 dari 3",
    },
    Slide {
        illustration: IllustrationKind::Cubes,
        title: "Satu Wallet, Banyak Jaringan",
        body: "Kelola aset di berbagai blockchain dari satu aplikasi dengan tampilan yang sederhana.",
        label: "Perkenalan 3 dari 3",
    },
];

#[component]
pub fn Welcome() -> Element {
    let navigator = use_navigator();
    let mut index = use_signal(|| 0usize);

    let current = *index.read();
    let slide = &SLIDES[current];
    let is_last = current + 1 == SLIDES.len();
    let primary_label = if is_last { "Mulai Sekarang" } else { "Lanjut" };

    rsx! {
        main { class: "screen welcome",
            nav { class: "pager", "aria-label": "Perkenalan",
                for (position, item) in SLIDES.iter().enumerate() {
                    button {
                        key: "{position}",
                        r#type: "button",
                        class: if position == current { "pager-dot pager-dot-active" } else { "pager-dot" },
                        "aria-label": item.label,
                        onclick: move |_| index.set(position),
                    }
                }
            }

            div { class: "welcome-stage",
                div { key: "{current}", class: "welcome-slide",
                    Illustration { kind: slide.illustration }
                    div { class: "welcome-copy",
                        h1 { class: "title-xl", "{slide.title}" }
                        p { class: "welcome-body", "{slide.body}" }
                    }
                }
            }

            div { class: "welcome-actions",
                Button {
                    label: "{primary_label}",
                    trailing: IconName::ArrowRight,
                    onclick: move |_| {
                        if is_last {
                            let _ = navigator.push(Route::ChooseOption {});
                        } else {
                            index.set(current + 1);
                        }
                    },
                }
                if !is_last {
                    Button {
                        label: "Lewati",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| {
                            let _ = navigator.push(Route::ChooseOption {});
                        },
                    }
                }
            }
        }
    }
}
