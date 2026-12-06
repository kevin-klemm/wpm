//! `wpm`: a minimal typing test for the terminal.
//!
//! The crate is split so that everything which decides a score is pure and
//! testable without a terminal:
//!
//! - [`core`]: the typing engine, scoring, text generation and settings.
//! - [`storage`]: settings and personal bests behind a key-value store.
//! - [`app`]: the session controller that turns [`app::Command`]s into test
//!   state, with no terminal I/O.
//! - [`input`]: maps key presses to commands.
//! - [`ui`]: draws the application with ratatui.
//! - [`content`]: the bundled word lists and quotes.
//!
//! `main.rs` is the composition root: the only place that touches the real
//! terminal, clock, random source and filesystem.

pub mod app;
pub mod cli;
pub mod content;
pub mod core;
pub mod input;
pub mod storage;
pub mod ui;
