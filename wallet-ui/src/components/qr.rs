//! QR code rendered as inline SVG.

use dioxus::prelude::*;
use qrcode::QrCode;
use qrcode::render::svg;

fn render_svg(data: &str, size: u32) -> Option<String> {
    let code = QrCode::new(data.as_bytes()).ok()?;
    let image = code
        .render::<svg::Color>()
        .min_dimensions(size, size)
        .dark_color(svg::Color("#0B0F1A"))
        .light_color(svg::Color("#FFFFFF"))
        .build();
    // Drop the XML declaration so the markup can be embedded in an HTML page.
    image.find("<svg").map(|start| image[start..].to_string())
}

/// QR code of `data` on a white background (white quiet zone included, for reliable scanning).
#[component]
pub fn QrImage(data: String, #[props(default = 224)] size: u32) -> Element {
    match render_svg(&data, size) {
        Some(markup) => rsx! {
            div {
                class: "qr",
                role: "img",
                "aria-label": "QR code alamat",
                dangerous_inner_html: markup,
            }
        },
        None => rsx! {
            div { class: "qr qr-error", "QR code tidak dapat dibuat." }
        },
    }
}
