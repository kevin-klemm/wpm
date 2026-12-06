//! Pure logic with no terminal or filesystem access: everything that decides
//! a score.
//!
//! The engine ([`typing_test::TypingTest`]) never branches on a mode's name.
//! Modes differ only by their [`rules::ModeRules`] and by the
//! [`text::sources::TextSource`] that supplies their words, so adding a mode
//! means adding rules and a source, not editing the engine.

pub mod bests;
pub mod clock;
pub mod factory;
pub mod ports;
pub mod random;
pub mod rules;
pub mod sampler;
pub mod scoring;
pub mod settings;
pub mod text;
pub mod typing_test;
pub mod word;
