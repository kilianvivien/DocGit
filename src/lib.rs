//! The core of DocGit: the same results in the browser and on the desktop.
pub mod formats;
pub mod map;
mod matching;
mod plain;
pub mod project;
mod received;
pub mod store;
mod words;
pub use matching::{Match, pair};
pub use words::compare;

#[cfg(target_arch = "wasm32")]
mod bridge;
