//! Display formatting helpers.

/// Shortens an address for display, e.g. `0x71b2…9f4e`. Short values are returned as is.
pub fn shorten_address(address: &str) -> String {
    const HEAD: usize = 6;
    const TAIL: usize = 4;

    let chars: Vec<char> = address.chars().collect();
    if chars.len() <= HEAD + TAIL + 1 {
        return address.to_string();
    }
    let head: String = chars[..HEAD].iter().collect();
    let tail: String = chars[chars.len() - TAIL..].iter().collect();
    format!("{head}…{tail}")
}

/// Formats an integer amount given in the smallest unit (for example wei) as a decimal string
/// with at most `max_fraction` fraction digits. Trailing zeros are trimmed and the value is
/// truncated, never rounded up. A non-zero value that would display as zero is shown as
/// `<0.000001` (matching `max_fraction`).
pub fn format_units(raw: &str, decimals: u32, max_fraction: usize) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return "0".to_string();
    }

    let decimals = decimals as usize;
    let padded = if digits.len() <= decimals {
        format!("{}{}", "0".repeat(decimals + 1 - digits.len()), digits)
    } else {
        digits
    };

    let (whole, fraction) = padded.split_at(padded.len() - decimals);
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };

    let shown: String = fraction.chars().take(max_fraction).collect();
    let shown = shown.trim_end_matches('0');

    if shown.is_empty() {
        let has_hidden_value = fraction.chars().any(|c| c != '0');
        if whole == "0" && has_hidden_value && max_fraction > 0 {
            return format!("<0.{}1", "0".repeat(max_fraction - 1));
        }
        whole.to_string()
    } else {
        format!("{whole}.{shown}")
    }
}

/// Text shown instead of amounts while balances are hidden.
pub const HIDDEN_VALUE: &str = "••••••";

/// Formats a fiat value, e.g. `$1,234.56` or `Rp 1.234.567`. Tiny positive amounts show as
/// `<$0.01`.
pub fn format_fiat(value: f64, currency: &str) -> String {
    let (symbol, decimals, thousands, decimal): (&str, usize, char, char) = match currency {
        "IDR" => ("Rp ", 0, '.', ','),
        "JPY" => ("¥", 0, ',', '.'),
        "EUR" => ("€", 2, ',', '.'),
        "SGD" => ("S$", 2, ',', '.'),
        "MYR" => ("RM ", 2, ',', '.'),
        _ => ("$", 2, ',', '.'),
    };
    if decimals == 2 && value > 0.0 && value < 0.01 {
        return format!("<{symbol}0.01");
    }

    let text = format!("{:.*}", decimals, value.abs());
    let (whole, fraction) = text.split_once('.').unwrap_or((text.as_str(), ""));
    let mut grouped = String::new();
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index) % 3 == 0 {
            grouped.push(thousands);
        }
        grouped.push(digit);
    }

    let sign = if value < 0.0 { "-" } else { "" };
    if fraction.is_empty() {
        format!("{sign}{symbol}{grouped}")
    } else {
        format!("{sign}{symbol}{grouped}{decimal}{fraction}")
    }
}

/// Formats a percentage change with its sign, e.g. `+1.24%`.
pub fn format_percent(change: f64) -> String {
    if change > 0.0 {
        format!("+{change:.2}%")
    } else {
        format!("{change:.2}%")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_long_addresses_only() {
        assert_eq!(
            shorten_address("0x71b2aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa9f4e"),
            "0x71b2…9f4e"
        );
        assert_eq!(shorten_address("0x1234"), "0x1234");
    }

    #[test]
    fn formats_fiat() {
        assert_eq!(format_fiat(1234.5, "USD"), "$1,234.50");
        assert_eq!(format_fiat(1234567.0, "IDR"), "Rp 1.234.567");
        assert_eq!(format_fiat(0.001, "USD"), "<$0.01");
        assert_eq!(format_fiat(0.0, "USD"), "$0.00");
    }

    #[test]
    fn formats_units() {
        assert_eq!(format_units("1500000000000000000", 18, 6), "1.5");
        assert_eq!(format_units("0", 18, 6), "0");
        assert_eq!(format_units("123", 6, 6), "0.000123");
        assert_eq!(format_units("1", 18, 6), "<0.000001");
        assert_eq!(format_units("42", 0, 6), "42");
        assert_eq!(format_units("", 8, 6), "0");
    }
}
