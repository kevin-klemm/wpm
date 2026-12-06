//! `wpm`: a minimal typing test for the terminal.
//!
//! The crate is split so that everything which decides a score is pure and
//! testable without a terminal:
//!
//! - [`core`]: the typing engine, scoring, text generation and settings.
//! - [`storage`]: JSON implementations of the storage ports in
//!   [`core::ports`], over a key-value store.
//! - [`app`]: the session controller that turns [`app::Command`]s into test
//!   state, with no terminal I/O.
//! - [`input`]: maps key presses to commands, one key map per screen.
//! - [`ui`]: draws the application with ratatui.
//! - [`runtime`]: the event loop, over any input source and backend.
//! - [`content`]: the bundled word lists and quotes.
//!
//! `main.rs` is the composition root: the only place that touches the real
//! terminal, clocks, random source and filesystem.

pub mod app;
pub mod cli;
pub mod content;
pub mod core;
pub mod input;
pub mod runtime;
pub mod storage;
pub mod ui;
