//! Core of Unifil: one model, commands that mutate it, derived labels and RGIE rules.
//!
//! This crate must compile natively (desktop, through Tauri) and to WebAssembly (web).
//! It therefore never touches the file system, the network, threads or the system clock:
//! the shell that embeds it provides those services. See `docs/adr/0002-cible-web.md`.

pub mod ai;
pub mod album;
pub mod bathroom;
pub mod board_view;
pub mod calc;
pub mod catalog;
pub mod command;
pub mod dossier;
pub mod engine;
pub mod fault;
pub mod file;
pub mod labels;
pub mod layout;
pub mod lesson;
pub mod listing;
pub mod load;
mod metrics;
mod migrate;
pub mod model;
pub mod pdf;
pub mod picture;
pub mod plan;
pub mod reach;
pub mod rules;
pub mod situation;
pub mod symbols;
pub mod templates;
pub mod thumbnail;
pub mod trial;
pub mod trikker;
pub mod trikker_plan;
pub mod trikker_read;

pub use command::{Command, CoreError};
pub use engine::{Engine, Reply, Request, Screen, View};
pub use model::*;

#[cfg(test)]
mod typescript;
