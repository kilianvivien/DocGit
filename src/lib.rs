//! The core of DocGit: the same results in the browser and on the desktop.
mod contribution;
pub mod document;
pub mod formats;
pub mod map;
mod matching;
pub mod pages;
mod points;
pub mod project;
mod received;
pub mod store;
mod words;
pub use matching::{Match, pair};
pub use words::compare;

#[cfg(target_arch = "wasm32")]
mod bridge;
