//! Activity of this app: transactions that were sent, with explorer links.

use std::time::{SystemTime, UNIX_EPOCH};

use block_explorers::get_block_explorers;
use dioxus::prelude::*;
use primitives::Chain;

use crate::components::{ScreenHeader, SettingsRow, IconName};
use crate::format::shorten_address;
use crate::links::open_url;
use crate::state::{AppState, ToastKind};
use crate::storage::{Activity, ActivityKind, ActivityStatus};

/// One row of the list.
struct Item {
    hash: String,
    chain: Chain,
    kind: ActivityKind,
    title: String,
    subtitle: String,
}

fn relative_time(created_at: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(created_at);
    let seconds = now.saturating_sub(created_at);
    match seconds {
        0..=59 => "baru saja".to_string(),
        60..=3599 => format!("{} menit lalu", seconds / 60),
        3600..=86_399 => format!("{} jam lalu", seconds / 3600),
        _ => format!("{} hari lalu", seconds / 86_400),
    }
}

fn describe(activity: &Activity) -> Item {
    let verb = match activity.kind {
        ActivityKind::Sent => "Kirim",
        ActivityKind::Swap => "Swap",
    };
    let status = match activity.status {
        ActivityStatus::Pending => "terkirim ke jaringan",
        ActivityStatus::Confirmed => "berhasil",
        ActivityStatus::Failed => "gagal",
    };
    Item {
        hash: activity.hash.clone(),
        chain: activity.chain,
        kind: activity.kind,
        title: format!("{verb} {}", activity.summary),
        subtitle: format!(
            "{} · {} · {}",
            status,
            relative_time(activity.created_at),
            shorten_address(&activity.recipient)
        ),
    }
}

#[component]
pub fn Notifications() -> Element {
    let app = use_context::<AppState>();

    // Opening the screen marks everything as seen.
    use_effect(move || {
        if app.activities.peek().iter().any(|item| !item.read) {
            if let Err(error) = app.mark_activities_read() {
                app.show_toast(ToastKind::Error, error.describe());
            }
        }
    });

    let items: Vec<Item> = app.activities.read().iter().map(describe).collect();
    let is_empty = items.is_empty();

    rsx! {
        main { class: "screen",
            ScreenHeader { title: "Notifikasi" }

            if is_empty {
                p { class: "empty-state",
                    "Belum ada aktivitas. Transaksi yang dikirim dari aplikasi ini muncul di sini."
                }
            } else {
                div { class: "settings-list",
                    for item in items {
                        SettingsRow {
                            key: "{item.hash}",
                            icon: if item.kind == ActivityKind::Swap { IconName::Swap } else { IconName::ArrowUp },
                            title: item.title.clone(),
                            subtitle: item.subtitle.clone(),
                            onclick: {
                                let hash = item.hash.clone();
                                let chain = item.chain;
                                move |_| {
                                    if let Some(explorer) = get_block_explorers(chain).first() {
                                        open_url(app, &explorer.get_tx_url(&hash));
                                    }
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}
