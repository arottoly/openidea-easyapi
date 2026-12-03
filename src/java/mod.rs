//! Java syntax needed to find the method at the caret.
//!
//! Tree-sitter Java builds the tree. Positions match the editor: 0-based lines
//! and UTF-16 columns. This is structural parsing of one compilation unit, not
//! a type checker. Cross-file types wait until a later phase.

mod cursor;
mod parse;

pub use parse::locate;

#[cfg(test)]
pub(crate) use cursor::position;
