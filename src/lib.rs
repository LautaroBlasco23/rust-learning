//! Core library for `learn-rust`.
//!
//! The library knows how to discover problem content on disk, track the
//! learner's progress, compile and run solutions with `rustc`, and render
//! problem statements / Rust code for a terminal UI. The binary in
//! `main.rs` is a thin CLI on top of this API; the TUI (a later task)
//! builds on the same types.

pub mod content;
pub mod highlight;
pub mod markdown;
pub mod runner;
pub mod state;
pub mod ui;
pub mod verify;
