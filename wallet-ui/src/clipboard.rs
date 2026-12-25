//! Clipboard access through the webview.
//!
//! The text is passed to JavaScript through the eval channel (never formatted into the
//! script), then copied with the async Clipboard API when the context is secure, falling
//! back to `execCommand("copy")`. The script reports whether the copy succeeded.

use dioxus::prelude::*;

use crate::state::{AppState, ToastKind};

const COPY_SCRIPT: &str = r#"
const text = await dioxus.recv();
try {
  if (navigator.clipboard && window.isSecureContext) {
    await navigator.clipboard.writeText(text);
    return true;
  }
} catch (error) {}
try {
  const area = document.createElement("textarea");
  area.value = text;
  area.setAttribute("readonly", "");
  area.style.position = "fixed";
  area.style.opacity = "0";
  document.body.appendChild(area);
  area.select();
  area.setSelectionRange(0, text.length);
  const copied = document.execCommand("copy");
  document.body.removeChild(area);
  return copied;
} catch (error) {
  return false;
}
"#;

/// Copies `text` to the system clipboard. Returns `false` when the webview refused.
pub async fn copy_to_clipboard(text: &str) -> bool {
    let eval = document::eval(COPY_SCRIPT);
    if eval.send(text).is_err() {
        return false;
    }
    eval.join::<bool>().await.unwrap_or(false)
}

/// Copies `text` in the background and reports the outcome with a toast.
pub fn copy_with_toast(app: AppState, text: String, success_message: &'static str) {
    spawn(async move {
        if copy_to_clipboard(&text).await {
            app.show_toast(ToastKind::Success, success_message);
        } else {
            app.show_toast(ToastKind::Error, "Gagal menyalin ke clipboard.");
        }
    });
}
