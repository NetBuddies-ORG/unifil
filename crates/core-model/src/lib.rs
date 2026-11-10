//! Core of Unifil: one model, commands that mutate it, derived labels and RGIE rules.
//!
//! This crate must compile natively (desktop, through Tauri) and to WebAssembly (web).
//! It therefore never touches the file system, the network, threads or the system clock:
//! the shell that embeds it provides those services. See `docs/adr/0002-cible-web.md`.

pub mod catalog;
pub mod command;
pub mod engine;
pub mod labels;
pub mod layout;
pub mod listing;
pub mod model;
pub mod rules;

pub use command::{Command, CoreError};
pub use engine::{Engine, Entitlements, Reply, Request, View};
pub use model::*;
