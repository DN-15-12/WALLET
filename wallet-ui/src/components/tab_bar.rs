//! Bottom navigation bar of the main tabs.

use dioxus::prelude::*;

use super::{Icon, IconName};

/// The main tabs of the app.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Home,
    Wallet,
    Browser,
    Settings,
}

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Self::Home => "Beranda",
            Self::Wallet => "Wallet",
            Self::Browser => "Browser",
            Self::Settings => "Pengaturan",
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::Home => IconName::Home,
            Self::Wallet => IconName::Wallet,
            Self::Browser => IconName::Compass,
            Self::Settings => IconName::Settings,
        }
    }
}

const TABS: [Tab; 4] = [Tab::Home, Tab::Wallet, Tab::Browser, Tab::Settings];

/// Tab bar with the active tab highlighted. Selecting a tab is reported through `onselect`.
#[component]
pub fn TabBar(active: Tab, onselect: EventHandler<Tab>) -> Element {
    rsx! {
        nav { class: "tab-bar", "aria-label": "Navigasi utama",
            for (index, &tab) in TABS.iter().enumerate() {
                button {
                    key: "{index}",
                    r#type: "button",
                    class: if tab == active { "tab-item tab-item-active" } else { "tab-item" },
                    onclick: move |_| onselect.call(tab),
                    Icon { name: tab.icon(), size: 22 }
                    span { {tab.label()} }
                }
            }
        }
    }
}
