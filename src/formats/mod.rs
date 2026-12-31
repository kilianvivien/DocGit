//! Reading documents and writing clean copies. Input is untrusted and nothing is
//! loaded from outside the file.
pub mod docx;
pub mod export;
pub mod markdown;
pub(crate) mod objects;
pub mod odt;
pub mod other;
pub mod pdf;
mod reuse;
mod tags;
pub mod text;
pub use reuse::Tally;
pub(crate) mod zip;

/// A comment as a file has it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Remark {
    pub who: String,
    /// The local date and time, such as `2026-12-26T12:10:00`.
    pub date: String,
    pub text: String,
    /// The one it answers, by its place in the list.
    pub parent: Option<usize>,
    pub done: bool,
    pub places: Vec<Spot>,
    /// The words it is about. They can be gone when a tracked change deletes them.
    pub quote: String,
}

/// Characters of one paragraph, item or cell, by its place among them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub line: usize,
    pub from: usize,
    pub to: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Some other kind of file.
    NotADocument,
    /// Encrypted, or in the format used before 2007. Both come in the same container.
    Protected,
    /// Damaged, or built in a way no word processor would.
    Unreadable,
    TooLarge,
}
