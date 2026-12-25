//! Inline callout for hints and warnings.

use dioxus::prelude::*;

use super::{Icon, IconName};

/// Severity of a [`Notice`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum NoticeKind {
    #[default]
    Info,
    Warning,
    Danger,
}

/// Rounded callout with an icon and a short text.
#[component]
pub fn Notice(text: String, #[props(default)] kind: NoticeKind) -> Element {
    let (class, icon) = match kind {
        NoticeKind::Info => ("notice notice-info", IconName::Info),
        NoticeKind::Warning => ("notice notice-warning", IconName::AlertTriangle),
        NoticeKind::Danger => ("notice notice-danger", IconName::AlertTriangle),
    };

    rsx! {
        div { class: "{class}", role: "note",
            Icon { name: icon, size: 18 }
            span { "{text}" }
        }
    }
}
