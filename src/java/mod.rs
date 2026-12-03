//! Java syntax for the method at the caret and the types it names.
//!
//! Tree-sitter Java builds the tree. Positions match the editor: 0-based lines
//! and UTF-16 columns. Types in other files are read on demand.

mod cursor;
mod doc;
mod parse;

pub use doc::analyze;

pub(crate) use cursor::{offset, position};
