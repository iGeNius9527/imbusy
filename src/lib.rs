pub mod action;
pub mod agents;
pub mod app;
pub mod cli;
pub mod collab;
pub mod config;
pub mod content;
pub mod layout;
pub mod local;
pub mod sim;
pub mod terminal;
pub mod theme;
pub mod ui;
pub mod util;

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
