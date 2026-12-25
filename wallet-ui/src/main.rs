//! DnWallet UI entry point (Rust + Dioxus 0.7).
//!
//! The binary is intentionally thin: all platform specific launch configuration lives in
//! [`startup`], the root component in [`app`] and the route table in [`navigation`].

mod app;
mod clipboard;
mod components;
mod core_bridge;
mod format;
mod links;
mod navigation;
mod pages;
mod platform;
mod startup;
mod state;
mod storage;
mod theme;
mod validation;

fn main() {
    startup::launch();
}
