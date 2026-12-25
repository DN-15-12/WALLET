//! Route table, layouts and navigation decisions.
//!
//! This is the single place that knows which screen follows which.

use dioxus::prelude::*;
use primitives::Chain;

use crate::components::{Tab, TabBar, ToastHost};
use crate::core_bridge::chain_id;
use crate::pages::{
    About, AddToken, Appearance, AssetDetail, Browser, ChangePassword, ChooseOption, CreateSeed,
    CreateVerify, DeleteWallet, Home, ImportPhrase, Networks, Notifications, Receive, Security,
    SetPassword, Settings, SetupDone, Splash, Tokens, ViewPhrase, WalletTab, Welcome,
};
use crate::state::AppState;
use crate::storage::ThemeMode;

/// All screens of the application.
#[derive(Clone, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppFrame)]
        #[route("/")]
        Splash {},
        #[route("/welcome")]
        Welcome {},
        #[route("/choose")]
        ChooseOption {},
        #[route("/create")]
        CreateSeed {},
        #[route("/create/verify")]
        CreateVerify {},
        #[route("/import")]
        ImportPhrase {},
        #[route("/setup/password")]
        SetPassword {},
        #[route("/setup/done")]
        SetupDone {},
        #[layout(TabShell)]
            #[route("/home")]
            Home {},
            #[route("/wallet")]
            WalletTab {},
            #[route("/browser")]
            Browser {},
            #[route("/settings")]
            Settings {},
        #[end_layout]
        #[route("/receive/:chain_id")]
        Receive { chain_id: String },
        #[route("/tokens")]
        Tokens {},
        #[route("/networks")]
        Networks {},
        #[route("/security")]
        Security {},
        #[route("/security/phrase")]
        ViewPhrase {},
        #[route("/security/password")]
        ChangePassword {},
        #[route("/security/delete")]
        DeleteWallet {},
        #[route("/about")]
        About {},
        #[route("/appearance")]
        Appearance {},
        #[route("/notifications")]
        Notifications {},
        #[route("/asset/:asset_id")]
        AssetDetail { asset_id: String },
        #[route("/add-token")]
        AddToken {},
}

/// Ways to obtain a wallet, offered by the "Pilih Opsi" screen.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WalletEntry {
    Create,
    Import,
}

/// First screen of the flow that starts the given wallet entry.
pub fn entry_route(entry: WalletEntry) -> Route {
    match entry {
        WalletEntry::Create => Route::CreateSeed {},
        WalletEntry::Import => Route::ImportPhrase {},
    }
}

/// Screen shown after start-up.
pub fn post_boot_route(has_wallets: bool) -> Route {
    if has_wallets {
        Route::Home {}
    } else {
        Route::Welcome {}
    }
}

/// Screen that shows the receive address of `chain`.
pub fn receive_route(chain: Chain) -> Route {
    Route::Receive {
        chain_id: chain_id(chain),
    }
}

/// Layout shared by all routes: a phone-width frame that is centered on large windows.
#[component]
fn AppFrame() -> Element {
    let app = use_context::<AppState>();
    let stage_class = match app.settings.read().theme {
        ThemeMode::Dark => "stage",
        ThemeMode::Light => "stage theme-light",
        ThemeMode::System => "stage theme-system",
    };

    rsx! {
        div { class: stage_class,
            div { class: "frame",
                Outlet::<Route> {}
                ToastHost {}
            }
        }
    }
}

/// Layout of the three main tabs: content plus the bottom tab bar.
#[component]
fn TabShell() -> Element {
    let navigator = use_navigator();
    let route = use_route::<Route>();

    let active = match route {
        Route::WalletTab {} => Tab::Wallet,
        Route::Browser {} => Tab::Browser,
        Route::Settings {} => Tab::Settings,
        _ => Tab::Home,
    };

    rsx! {
        div { class: "shell",
            div { class: "shell-content",
                Outlet::<Route> {}
            }
            TabBar {
                active,
                onselect: move |tab| {
                    let target = match tab {
                        Tab::Home => Route::Home {},
                        Tab::Wallet => Route::WalletTab {},
                        Tab::Browser => Route::Browser {},
                        Tab::Settings => Route::Settings {},
                    };
                    let _ = navigator.replace(target);
                },
            }
        }
    }
}
