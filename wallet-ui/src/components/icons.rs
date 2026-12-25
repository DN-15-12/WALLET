//! Inline SVG icon set (24x24 grid, 2px round strokes, `currentColor`).
//!
//! Every icon is a list of SVG path data strings, so a single `Icon` component renders the
//! whole set without extra markup types. The set also covers icons that later parts use
//! (navigation bar, quick actions, settings).

use dioxus::prelude::*;

/// Names of the available icons.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IconName {
    AlertTriangle,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    Bell,
    Check,
    ChevronLeft,
    ChevronRight,
    Compass,
    Copy,
    Download,
    Eye,
    EyeOff,
    Globe,
    Grid,
    Home,
    Info,
    Key,
    Lock,
    Plus,
    Power,
    Refresh,
    Scan,
    Search,
    Settings,
    ShieldCheck,
    Sun,
    Swap,
    Trash,
    Wallet,
    X,
}

impl IconName {
    /// SVG path data making up the icon.
    fn paths(self) -> &'static [&'static str] {
        match self {
            Self::AlertTriangle => &[
                "M10.3 3.9L1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z",
                "M12 9v4",
                "M12 17h.01",
            ],
            Self::ArrowDown => &["M12 5v14", "M19 12l-7 7-7-7"],
            Self::ArrowLeft => &["M19 12H5", "M12 19l-7-7 7-7"],
            Self::ArrowRight => &["M5 12h14", "M12 5l7 7-7 7"],
            Self::ArrowUp => &["M12 19V5", "M5 12l7-7 7 7"],
            Self::Bell => &[
                "M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9",
                "M13.7 21a2 2 0 0 1-3.4 0",
            ],
            Self::Check => &["M20 6L9 17l-5-5"],
            Self::ChevronLeft => &["M15 18l-6-6 6-6"],
            Self::ChevronRight => &["M9 18l6-6-6-6"],
            Self::Compass => &[
                "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z",
                "M16.2 7.8l-2.1 6.3-6.3 2.1 2.1-6.3z",
            ],
            Self::Copy => &[
                "M10 9h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-9a2 2 0 0 1-2-2v-9a2 2 0 0 1 2-2z",
                "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1",
            ],
            Self::Download => &[
                "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4",
                "M7 10l5 5 5-5",
                "M12 15V3",
            ],
            Self::Eye => &[
                "M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z",
                "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
            ],
            Self::EyeOff => &[
                "M17.9 17.9A10.9 10.9 0 0 1 12 20c-7 0-11-8-11-8a18.5 18.5 0 0 1 5.1-5.9",
                "M9.9 4.2A9.1 9.1 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.2 3.2",
                "M1 1l22 22",
                "M14.1 14.1a3 3 0 1 1-4.2-4.2",
            ],
            Self::Globe => &[
                "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z",
                "M2 12h20",
                "M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z",
            ],
            Self::Grid => &[
                "M4 4h6v6H4z",
                "M14 4h6v6h-6z",
                "M4 14h6v6H4z",
                "M14 14h6v6h-6z",
            ],
            Self::Home => &["M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z"],
            Self::Info => &[
                "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z",
                "M12 16v-4",
                "M12 8h.01",
            ],
            Self::Key => &[
                "M21 2l-2 2m-7.61 7.61a5.5 5.5 0 1 1-7.778 7.778 5.5 5.5 0 0 1 7.777-7.777zm0 0L15.5 7.5m0 0l3 3L22 7l-3-3m-3.5 3.5L19 4",
            ],
            Self::Lock => &[
                "M6 11h12a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2z",
                "M8 11V7a4 4 0 0 1 8 0v4",
            ],
            Self::Plus => &["M12 5v14", "M5 12h14"],
            Self::Power => &["M18.4 6.6a9 9 0 1 1-12.8 0", "M12 2v10"],
            Self::Refresh => &["M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8", "M21 3v5h-5"],
            Self::Scan => &[
                "M3 7V5a2 2 0 0 1 2-2h2",
                "M17 3h2a2 2 0 0 1 2 2v2",
                "M21 17v2a2 2 0 0 1-2 2h-2",
                "M7 21H5a2 2 0 0 1-2-2v-2",
                "M7 12h10",
            ],
            Self::Search => &["M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16z", "M21 21l-4.3-4.3"],
            Self::Settings => &[
                "M10.08 4.85 L10.58 2.51 L13.42 2.51 L13.92 4.85 A7.40 7.40 0 0 1 15.70 5.59 L17.71 4.28 L19.72 6.29 L18.41 8.30 A7.40 7.40 0 0 1 19.15 10.08 L21.49 10.58 L21.49 13.42 L19.15 13.92 A7.40 7.40 0 0 1 18.41 15.70 L19.72 17.71 L17.71 19.72 L15.70 18.41 A7.40 7.40 0 0 1 13.92 19.15 L13.42 21.49 L10.58 21.49 L10.08 19.15 A7.40 7.40 0 0 1 8.30 18.41 L6.29 19.72 L4.28 17.71 L5.59 15.70 A7.40 7.40 0 0 1 4.85 13.92 L2.51 13.42 L2.51 10.58 L4.85 10.08 A7.40 7.40 0 0 1 5.59 8.30 L4.28 6.29 L6.29 4.28 L8.30 5.59 A7.40 7.40 0 0 1 10.08 4.85 Z",
                "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
            ],
            Self::ShieldCheck => &["M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z", "M9 12l2 2 4-4"],
            Self::Sun => &[
                "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
                "M12 2v2",
                "M12 20v2",
                "M4.9 4.9l1.4 1.4",
                "M17.7 17.7l1.4 1.4",
                "M2 12h2",
                "M20 12h2",
                "M4.9 19.1l1.4-1.4",
                "M17.7 6.3l1.4-1.4",
            ],
            Self::Swap => &["M7 4L3 8l4 4", "M3 8h14", "M17 20l4-4-4-4", "M21 16H7"],
            Self::Trash => &[
                "M3 6h18",
                "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6",
                "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2",
                "M10 11v6",
                "M14 11v6",
            ],
            Self::Wallet => &[
                "M20 7H5a2 2 0 0 1 0-4h13v4",
                "M3 5v14a2 2 0 0 0 2 2h15a1 1 0 0 0 1-1V8a1 1 0 0 0-1-1",
                "M16 14h.01",
            ],
            Self::X => &["M18 6L6 18", "M6 6l12 12"],
        }
    }
}

/// Renders an icon. It inherits the surrounding text colour.
#[component]
pub fn Icon(
    name: IconName,
    #[props(default = 20)] size: u32,
    #[props(default)] class: String,
) -> Element {
    rsx! {
        svg {
            class: "icon {class}",
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            for path_data in name.paths() {
                path { key: "{path_data}", d: "{path_data}" }
            }
        }
    }
}
