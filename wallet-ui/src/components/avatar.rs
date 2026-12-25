//! Round badge that identifies a chain / coin.

use dioxus::prelude::*;

/// Brand colours of well-known chains; other chains get a stable colour derived from the id.
fn brand_colors(chain_id: &str) -> (String, String) {
    let known = match chain_id {
        "bitcoin" => Some(("#F7931A", "#D97706")),
        "ethereum" => Some(("#8C9EFF", "#4F5BD5")),
        "smartchain" => Some(("#F3BA2F", "#D59A0B")),
        "solana" => Some(("#9945FF", "#14B8A6")),
        "tron" => Some(("#FF4B4B", "#C81E1E")),
        "ton" => Some(("#2AABEE", "#0A7BC2")),
        "polygon" => Some(("#8247E5", "#5B2FB8")),
        "arbitrum" => Some(("#28A0F0", "#1B6FB0")),
        "optimism" => Some(("#FF3B4E", "#C4031A")),
        "base" => Some(("#3B82F6", "#0039B3")),
        _ => None,
    };
    if let Some((from, to)) = known {
        return (from.to_string(), to.to_string());
    }
    let hue = chain_id
        .bytes()
        .fold(0u32, |acc, byte| acc.wrapping_mul(31).wrapping_add(u32::from(byte)))
        % 360;
    (
        format!("hsl({hue}, 70%, 58%)"),
        format!("hsl({hue}, 70%, 38%)"),
    )
}

/// Circular badge with the coin ticker on the chain's brand gradient.
#[component]
pub fn ChainAvatar(
    chain_id: String,
    symbol: String,
    #[props(default = 40)] size: u32,
) -> Element {
    let (from, to) = brand_colors(&chain_id);
    let text: String = symbol.chars().take(4).collect();
    let font_size = (f64::from(size) * 0.3).round() as u32;
    let style = format!(
        "width: {size}px; height: {size}px; font-size: {font_size}px; background: linear-gradient(135deg, {from}, {to});"
    );

    rsx! {
        span { class: "chain-avatar", style: "{style}", "aria-hidden": "true", "{text}" }
    }
}
