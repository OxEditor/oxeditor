#![forbid(unsafe_code)]

mod document;
mod line_index;
mod selection;
mod undo;

pub use document::{
    ByteOffset, DEFAULT_UNDO_LIMIT, Document, DocumentError, DocumentSource, EditOutcome,
    HeapSource, NewlineStyle, TextEdit,
};
pub use line_index::{LineCol, LineIndex};
pub use selection::{Anchor, Bias, Selection, next_grapheme_boundary, previous_grapheme_boundary};
pub use undo::UndoState;
