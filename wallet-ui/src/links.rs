//! Opening web links in the system browser (desktop and Android).

use crate::state::{AppState, ToastKind};

/// Opens `url` outside the app and reports a failure with a toast.
pub fn open_url(app: AppState, url: &str) {
    if webbrowser::open(url).is_err() {
        app.show_toast(ToastKind::Error, "Tidak dapat membuka browser.");
    }
}
