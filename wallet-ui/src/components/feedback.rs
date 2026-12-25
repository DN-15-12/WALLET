//! Feedback components: loading spinner and toast host.

use dioxus::prelude::*;

use super::{Icon, IconName};
use crate::state::{AppState, Toast, ToastKind};

/// Circular loading indicator.
#[component]
pub fn Spinner(#[props(default = 24)] size: u32) -> Element {
    rsx! {
        span {
            class: "spinner",
            role: "status",
            "aria-label": "Memuat",
            style: "width: {size}px; height: {size}px;",
        }
    }
}

impl ToastKind {
    fn css_class(self) -> &'static str {
        match self {
            Self::Info => "toast-info",
            Self::Success => "toast-success",
            Self::Error => "toast-error",
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::Info => IconName::Info,
            Self::Success => IconName::Check,
            Self::Error => IconName::AlertTriangle,
        }
    }
}

/// Renders the current toast of [`AppState`]. Mounted once in the app frame.
#[component]
pub fn ToastHost() -> Element {
    let app = use_context::<AppState>();
    let current: Option<Toast> = (*app.toast.read()).clone();

    // Resolve everything the markup needs up front: (id, css class, icon, message).
    let visible = current.map(|toast| {
        let class = format!("toast {}", toast.kind.css_class());
        (toast.id, class, toast.kind.icon(), toast.message)
    });

    rsx! {
        div { class: "toast-layer", "aria-live": "polite",
            if let Some((id, class, icon, message)) = visible {
                div { key: "{id}", class: "{class}",
                    Icon { name: icon, size: 18 }
                    span { "{message}" }
                }
            }
        }
    }
}
