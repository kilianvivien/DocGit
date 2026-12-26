//! Reading documents and writing clean copies. Input is untrusted and nothing is
//! loaded from outside the file.
pub mod docx;
pub mod export;
pub mod markdown;
pub mod pdf;
mod zip;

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
