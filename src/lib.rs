//! The core of DocGit: the same results in the browser and on the desktop.
mod comments;
mod context;
mod contribution;
pub mod document;
pub mod fonts;
pub mod formats;
pub mod map;
mod matching;
pub mod numbers;
pub mod pages;
pub mod picture;
mod points;
pub mod project;
mod received;
mod report;
pub mod store;
mod table;
mod words;
pub use matching::{Match, pair};
pub use words::compare;

#[cfg(target_arch = "wasm32")]
mod bridge;
