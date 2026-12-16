use std::collections::{HashMap, HashSet};
use std::io::{self, Write};

use crate::{Bias, Selection, UndoState};

/// A random-access UTF-8 source. Implementations must return exactly `buf.len()` bytes.
pub trait DocumentSource: Send + Sync {
    fn len(&self) -> u64;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn read_range(&self, offset: u64, buf: &mut [u8]) -> io::Result<()>;

    /// Stable identity of the original location, such as a canonical path.
    fn origin_id(&self) -> Option<String> {
        None
    }

    /// Adapter-defined identity of the original contents for conflict detection.
    fn origin_fingerprint(&self) -> Option<String> {
        None
    }

    /// Refresh adapter-held origin metadata after a successful save or Save As.
    fn refresh_origin(&mut self, _origin_id: String, _origin_fingerprint: String) {}
}

/// In-memory source used for new documents, pasted text, and tests.
#[derive(Debug)]
pub struct HeapSource {
    bytes: Vec<u8>,
}

impl HeapSource {
    pub fn new(bytes: Vec<u8>) -> io::Result<Self> {
        if std::str::from_utf8(&bytes).is_err() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "document source is not valid UTF-8",
            ));
        }
        Ok(Self { bytes })
    }
}

impl DocumentSource for HeapSource {
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read_range(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        let start = usize::try_from(offset)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "offset exceeds usize"))?;
        let end = start
            .checked_add(buf.len())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "range overflow"))?;
        let bytes = self.bytes.get(start..end).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "source range is out of bounds",
            )
        })?;
        buf.copy_from_slice(bytes);
        Ok(())
    }
}

pub const DEFAULT_UNDO_LIMIT: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteOffset(pub u64);

impl ByteOffset {
    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewlineStyle {
    Lf,
    Crlf,
    Cr,
    Mixed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    pub start: u64,
    pub end: u64,
    pub replacement: Vec<u8>,
}

impl TextEdit {
    pub fn new(start: u64, end: u64, replacement: impl Into<Vec<u8>>) -> Self {
        Self {
            start,
            end,
            replacement: replacement.into(),
        }
    }

    pub fn insert(offset: u64, text: &str) -> Self {
        Self::new(offset, offset, text.as_bytes().to_vec())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditOutcome {
    pub revision: u64,
    pub old_len: u64,
    pub new_len: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Piece {
    source: usize,
    source_offset: u64,
    len: u64,
}

/// A disk-backed UTF-8 document composed of immutable pieces.
///
/// Opening a document never materializes its full contents. Edits add immutable heap
/// chunks while unchanged regions continue to reference the original source.
pub struct Document {
    sources: Vec<Box<dyn DocumentSource>>,
    pieces: std::collections::VecDeque<Piece>,
    len: u64,
    revision: u64,
    saved_revision: u64,
    origin_id: Option<String>,
    origin_fingerprint: Option<String>,
    origin_source: Option<usize>,
    undo: UndoState,
}

#[derive(Debug, thiserror::Error)]
pub enum DocumentError {
    #[error("document range {start}..{end} is out of bounds for length {len}")]
    OutOfBounds { start: u64, end: u64, len: u64 },
    #[error("offset {0} is not a UTF-8 code-point boundary")]
    InvalidBoundary(u64),
    #[error("document range is not valid UTF-8")]
    InvalidUtf8,
    #[error("edit exceeds the configured undo memory limit ({limit} bytes)")]
    UndoLimit { limit: u64 },
    #[error(
        "document size overflow: edit at {offset} with replacement length {replacement_len} exceeds u64::MAX"
    )]
    SizeOverflow { offset: u64, replacement_len: u64 },
    #[error("document source is empty or has no initial piece")]
    EmptyDocument,
    #[error("document contains no text")]
    NoText,
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl Document {
    pub fn from_source(source: Box<dyn DocumentSource>) -> Self {
        let len = source.len();
        let origin_id = source.origin_id();
        let origin_fingerprint = source.origin_fingerprint();
        let origin_source = (origin_id.is_some() || origin_fingerprint.is_some()).then_some(0);
        let pieces = if len == 0 {
            std::collections::VecDeque::new()
        } else {
            std::collections::VecDeque::from([Piece {
                source: 0,
                source_offset: 0,
                len,
            }])
        };
        Self {
            sources: vec![source],
            pieces,
            len,
            revision: 0,
            saved_revision: 0,
            origin_id,
            origin_fingerprint,
            origin_source,
            undo: UndoState::new(DEFAULT_UNDO_LIMIT),
        }
    }

    /// Identity of the original location, retained even after its source is reclaimed.
    pub fn origin_id(&self) -> Option<&str> {
        self.origin_id.as_deref()
    }

    /// Fingerprint of the original contents for external-modification checks.
    pub fn origin_fingerprint(&self) -> Option<&str> {
        self.origin_fingerprint.as_deref()
    }

    /// Refresh the origin after a successful save or Save As.
    pub fn set_origin(&mut self, origin_id: String, origin_fingerprint: String) {
        if let Some(source_index) = self.origin_source
            && let Some(source) = self.sources.get_mut(source_index)
        {
            source.refresh_origin(origin_id.clone(), origin_fingerprint.clone());
        }
        self.origin_id = Some(origin_id);
        self.origin_fingerprint = Some(origin_fingerprint);
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, DocumentError> {
        Ok(Self::from_source(Box::new(HeapSource::new(bytes)?)))
    }

    pub fn from_text(text: impl Into<String>) -> Self {
        // A String is guaranteed to be valid UTF-8.
        Self::from_bytes(text.into().into_bytes()).expect("String must be valid UTF-8")
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision
    }

    pub fn mark_saved(&mut self) {
        self.saved_revision = self.revision;
    }

    pub fn set_undo_limit(&mut self, limit: u64) {
        self.undo.set_limit(limit);
        self.collect_sources();
    }

    pub fn undo_len(&self) -> usize {
        self.undo.undo_len()
    }

    pub fn redo_len(&self) -> usize {
        self.undo.redo_len()
    }

    pub fn clear_undo(&mut self) {
        self.undo.clear();
        self.collect_sources();
    }

    pub fn read_range(&self, start: u64, len: u64) -> Result<Vec<u8>, DocumentError> {
        let end = start.checked_add(len).ok_or(DocumentError::OutOfBounds {
            start,
            end: u64::MAX,
            len: self.len,
        })?;
        if start > end || end > self.len {
            return Err(DocumentError::OutOfBounds {
                start,
                end,
                len: self.len,
            });
        }
        let mut output = vec![
            0u8;
            usize::try_from(len).map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidInput, "requested range exceeds usize")
            })?
        ];
        self.copy_to_vec(start, end, &mut output)?;
        Ok(output)
    }

    pub fn slice(&self, start: u64, end: u64) -> Result<String, DocumentError> {
        if start > end || end > self.len {
            return Err(DocumentError::OutOfBounds {
                start,
                end,
                len: self.len,
            });
        }
        let bytes = self.read_range(start, end - start)?;
        String::from_utf8(bytes).map_err(|_| DocumentError::InvalidUtf8)
    }

    pub fn byte(&self, offset: u64) -> Result<u8, DocumentError> {
        if offset >= self.len {
            return Err(DocumentError::OutOfBounds {
                start: offset,
                end: offset + 1,
                len: self.len,
            });
        }
        let mut byte = [0u8; 1];
        self.copy_to_vec(offset, offset + 1, &mut byte)?;
        Ok(byte[0])
    }

    pub fn is_char_boundary(&self, offset: u64) -> Result<bool, DocumentError> {
        if offset > self.len {
            return Err(DocumentError::OutOfBounds {
                start: offset,
                end: offset,
                len: self.len,
            });
        }
        if offset == 0 || offset == self.len {
            return Ok(true);
        }
        Ok(!matches!(self.byte(offset)?, 0x80..=0xbf))
    }

    pub fn detect_newline_style(&self) -> NewlineStyle {
        let sample_len = self.len.min(64 * 1024);
        // Include one lookahead byte so a CR at the sample boundary is not
        // mistaken for a lone CR when the following byte is an LF.
        let read_len = if sample_len < self.len {
            sample_len + 1
        } else {
            sample_len
        };
        let Ok(bytes) = self.read_range(0, read_len) else {
            return NewlineStyle::Lf;
        };
        let sample = &bytes[..sample_len as usize];
        let mut lf = false;
        let mut crlf = false;
        let mut cr = false;
        for (index, byte) in sample.iter().copied().enumerate() {
            let next = bytes.get(index + 1).copied();
            match byte {
                b'\n' if index > 0 && sample[index - 1] == b'\r' => crlf = true,
                b'\n' => lf = true,
                b'\r' if next == Some(b'\n') => crlf = true,
                b'\r' => cr = true,
                _ => {}
            }
        }
        match (lf, crlf, cr) {
            (false, true, false) => NewlineStyle::Crlf,
            (true, false, false) => NewlineStyle::Lf,
            (false, false, true) => NewlineStyle::Cr,
            _ => NewlineStyle::Mixed,
        }
    }

    pub fn apply_edit(&mut self, edit: TextEdit) -> Result<EditOutcome, DocumentError> {
        self.validate_edit(&edit)?;
        if std::str::from_utf8(&edit.replacement).is_err() {
            return Err(DocumentError::InvalidUtf8);
        }
        let old_len = edit.end - edit.start;
        let undo_size = old_len.saturating_add(edit.replacement.len() as u64);
        if undo_size > self.undo.limit() {
            return Err(DocumentError::UndoLimit {
                limit: self.undo.limit(),
            });
        }
        let old_text = self.read_range(edit.start, old_len)?;
        let inverse = self.inverse_edit(&edit, old_text)?;
        let outcome = self.apply_edit_internal(&edit)?;
        self.undo.record(edit, inverse);
        Ok(outcome)
    }

    pub fn undo(&mut self) -> Result<Option<EditOutcome>, DocumentError> {
        let Some(entry) = self.undo.peek_undo() else {
            return Ok(None);
        };
        let outcome = self.apply_edit_internal(&entry.inverse)?;
        self.undo.pop_undo();
        self.undo.push_redo(entry.original);
        Ok(Some(outcome))
    }

    pub fn redo(&mut self) -> Result<Option<EditOutcome>, DocumentError> {
        let Some(edit) = self.undo.peek_redo() else {
            return Ok(None);
        };
        self.validate_edit(&edit)?;
        let old_len = edit.end - edit.start;
        let old_text = self.read_range(edit.start, old_len)?;
        let inverse = self.inverse_edit(&edit, old_text)?;
        let outcome = self.apply_edit_internal(&edit)?;
        // Keep the redo entry intact until every read and validation succeeds.
        self.undo.pop_redo();
        self.undo.record_after_redo(edit, inverse);
        Ok(Some(outcome))
    }

    pub fn selection(&self) -> Selection {
        Selection::new()
    }

    pub fn map_offset(&self, offset: u64, edit: &TextEdit, bias: Bias) -> u64 {
        if offset < edit.start {
            offset
        } else if offset > edit.end {
            offset - (edit.end - edit.start) + edit.replacement.len() as u64
        } else {
            match bias {
                Bias::Left => edit.start,
                Bias::Right => edit.start + edit.replacement.len() as u64,
            }
        }
    }

    /// Streams the document in bounded chunks without constructing a full String.
    pub fn write_to<W: Write>(&self, writer: &mut W) -> Result<(), DocumentError> {
        let mut piece_start = 0u64;
        let mut buffer = vec![0u8; 256 * 1024];
        for piece in &self.pieces {
            let mut written = 0u64;
            while written < piece.len {
                let count = (piece.len - written).min(buffer.len() as u64) as usize;
                self.copy_piece_to_vec(piece, piece.source_offset + written, &mut buffer[..count])?;
                writer.write_all(&buffer[..count])?;
                written += count as u64;
            }
            piece_start += piece.len;
        }
        debug_assert_eq!(piece_start, self.len);
        Ok(())
    }

    fn validate_edit(&self, edit: &TextEdit) -> Result<(), DocumentError> {
        if edit.start > edit.end || edit.end > self.len {
            return Err(DocumentError::OutOfBounds {
                start: edit.start,
                end: edit.end,
                len: self.len,
            });
        }
        if !self.is_char_boundary(edit.start)? || !self.is_char_boundary(edit.end)? {
            return Err(DocumentError::InvalidBoundary(
                if self.is_char_boundary(edit.start)? {
                    edit.end
                } else {
                    edit.start
                },
            ));
        }
        self.checked_edit_len(edit)?;
        Ok(())
    }

    fn inverse_edit(&self, edit: &TextEdit, old_text: Vec<u8>) -> Result<TextEdit, DocumentError> {
        let replacement_len =
            u64::try_from(edit.replacement.len()).map_err(|_| self.size_overflow(edit))?;
        let inverse_end = edit
            .start
            .checked_add(replacement_len)
            .ok_or_else(|| self.size_overflow(edit))?;
        Ok(TextEdit::new(edit.start, inverse_end, old_text))
    }

    fn checked_edit_len(&self, edit: &TextEdit) -> Result<u64, DocumentError> {
        let replacement_len =
            u64::try_from(edit.replacement.len()).map_err(|_| self.size_overflow(edit))?;
        let old_len = edit
            .end
            .checked_sub(edit.start)
            .ok_or(DocumentError::OutOfBounds {
                start: edit.start,
                end: edit.end,
                len: self.len,
            })?;
        let remaining_len = self
            .len
            .checked_sub(old_len)
            .ok_or(DocumentError::OutOfBounds {
                start: edit.start,
                end: edit.end,
                len: self.len,
            })?;
        remaining_len
            .checked_add(replacement_len)
            .ok_or_else(|| self.size_overflow(edit))
    }

    fn size_overflow(&self, edit: &TextEdit) -> DocumentError {
        DocumentError::SizeOverflow {
            offset: edit.start,
            replacement_len: u64::try_from(edit.replacement.len()).unwrap_or(u64::MAX),
        }
    }

    fn apply_edit_internal(&mut self, edit: &TextEdit) -> Result<EditOutcome, DocumentError> {
        let new_len = self.checked_edit_len(edit)?;
        let old_len = edit.end - edit.start;
        self.split_at(edit.end)?;
        self.split_at(edit.start)?;
        let (start_index, end_index) = self.piece_indices(edit.start, edit.end)?;
        self.pieces.drain(start_index..end_index);

        if !edit.replacement.is_empty() {
            let source_index = self.sources.len();
            self.sources
                .push(Box::new(HeapSource::new(edit.replacement.clone())?));
            self.pieces.insert(
                start_index,
                Piece {
                    source: source_index,
                    source_offset: 0,
                    len: edit.replacement.len() as u64,
                },
            );
        }

        self.len = new_len;
        self.revision += 1;
        self.coalesce_pieces();
        self.collect_sources();
        Ok(EditOutcome {
            revision: self.revision,
            old_len,
            new_len: self.len,
        })
    }

    fn coalesce_pieces(&mut self) {
        let pieces = std::mem::take(&mut self.pieces);
        for piece in pieces {
            if let Some(previous) = self.pieces.back_mut()
                && previous.source == piece.source
                && previous.source_offset + previous.len == piece.source_offset
            {
                previous.len += piece.len;
            } else {
                self.pieces.push_back(piece);
            }
        }
    }

    /// Drop immutable sources no longer referenced by any piece and compact indices.
    fn collect_sources(&mut self) {
        let mut referenced: HashSet<usize> = self.pieces.iter().map(|piece| piece.source).collect();
        if let Some(origin_source) = self.origin_source {
            referenced.insert(origin_source);
        }
        let mut remap = HashMap::new();
        let old_sources = std::mem::take(&mut self.sources);
        for (old_index, source) in old_sources.into_iter().enumerate() {
            if referenced.contains(&old_index) {
                remap.insert(old_index, self.sources.len());
                self.sources.push(source);
            }
        }
        for piece in &mut self.pieces {
            piece.source = remap[&piece.source];
        }
        if let Some(origin_source) = self.origin_source {
            self.origin_source = remap.get(&origin_source).copied();
        }
    }

    fn split_at(&mut self, offset: u64) -> Result<(), DocumentError> {
        if offset == 0 || offset == self.len {
            return Ok(());
        }
        let mut piece_start = 0u64;
        for index in 0..self.pieces.len() {
            let piece = self.pieces[index];
            let piece_end = piece_start + piece.len;
            if offset == piece_start || offset == piece_end {
                return Ok(());
            }
            if offset > piece_start && offset < piece_end {
                let left_len = offset - piece_start;
                let right_len = piece.len - left_len;
                self.pieces[index] = Piece {
                    source_offset: piece.source_offset,
                    len: left_len,
                    ..piece
                };
                self.pieces.insert(
                    index + 1,
                    Piece {
                        source_offset: piece.source_offset + left_len,
                        len: right_len,
                        ..piece
                    },
                );
                return Ok(());
            }
            piece_start = piece_end;
        }
        Err(DocumentError::OutOfBounds {
            start: offset,
            end: offset,
            len: self.len,
        })
    }

    fn piece_indices(&self, start: u64, end: u64) -> Result<(usize, usize), DocumentError> {
        if start == end {
            if start == self.len {
                return Ok((self.pieces.len(), self.pieces.len()));
            }
            let mut piece_start = 0u64;
            for (index, piece) in self.pieces.iter().enumerate() {
                let piece_end = piece_start + piece.len;
                if piece_end > start {
                    return Ok((index, index));
                }
                piece_start = piece_end;
            }
            return Err(DocumentError::OutOfBounds {
                start,
                end,
                len: self.len,
            });
        }
        let mut piece_start = 0u64;
        let mut start_index = None;
        for (index, piece) in self.pieces.iter().enumerate() {
            let piece_end = piece_start + piece.len;
            if start_index.is_none() && piece_end > start {
                start_index = Some(index);
            }
            if let Some(start_index) = start_index
                && piece_end >= end
            {
                return Ok((start_index, index + 1));
            }
            piece_start = piece_end;
        }
        if self.pieces.is_empty() && start == 0 && end == 0 {
            return Ok((0, 0));
        }
        Err(DocumentError::OutOfBounds {
            start,
            end,
            len: self.len,
        })
    }

    fn copy_to_vec(&self, start: u64, end: u64, output: &mut [u8]) -> Result<(), DocumentError> {
        debug_assert_eq!((end - start) as usize, output.len());
        let position = start;
        let mut output_offset = 0usize;
        let mut piece_start = 0u64;
        for piece in &self.pieces {
            let piece_end = piece_start + piece.len;
            let copy_start = position.max(piece_start);
            let copy_end = end.min(piece_end);
            if copy_start < copy_end {
                let len = (copy_end - copy_start) as usize;
                self.copy_piece_to_vec(
                    piece,
                    piece.source_offset + (copy_start - piece_start),
                    &mut output[output_offset..output_offset + len],
                )?;
                output_offset += len;
            }
            piece_start = piece_end;
            if piece_start >= end {
                break;
            }
        }
        if output_offset != output.len() {
            return Err(DocumentError::OutOfBounds {
                start,
                end,
                len: self.len,
            });
        }
        Ok(())
    }

    fn copy_piece_to_vec(
        &self,
        piece: &Piece,
        offset: u64,
        output: &mut [u8],
    ) -> Result<(), DocumentError> {
        self.sources
            .get(piece.source)
            .ok_or(DocumentError::EmptyDocument)?
            .read_range(offset, output)
            .map_err(DocumentError::Io)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Weak};

    use super::*;

    #[derive(Debug)]
    struct SyntheticSource;

    impl DocumentSource for SyntheticSource {
        fn len(&self) -> u64 {
            u64::MAX
        }

        fn read_range(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
            let end = offset
                .checked_add(buf.len() as u64)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "range overflow"))?;
            if end > self.len() {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "source range is out of bounds",
                ));
            }
            buf.fill(b'a');
            Ok(())
        }
    }

    #[derive(Debug)]
    struct TestSourceInner {
        source: HeapSource,
        fail_reads: AtomicBool,
        origin_id: Option<String>,
        origin_fingerprint: Option<String>,
    }

    impl DocumentSource for Arc<TestSourceInner> {
        fn len(&self) -> u64 {
            self.source.len()
        }

        fn read_range(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
            if self.fail_reads.load(Ordering::SeqCst) {
                return Err(io::Error::other("injected source read failure"));
            }
            self.source.read_range(offset, buf)
        }

        fn origin_id(&self) -> Option<String> {
            self.origin_id.clone()
        }

        fn origin_fingerprint(&self) -> Option<String> {
            self.origin_fingerprint.clone()
        }
    }

    fn test_source(text: &str) -> (Arc<TestSourceInner>, Weak<TestSourceInner>) {
        let source = Arc::new(TestSourceInner {
            source: HeapSource::new(text.as_bytes().to_vec()).unwrap(),
            fail_reads: AtomicBool::new(false),
            origin_id: None,
            origin_fingerprint: None,
        });
        let weak = Arc::downgrade(&source);
        (source, weak)
    }

    fn assert_document(document: &Document, expected: &str) {
        assert_eq!(document.slice(0, document.len()).unwrap(), expected);
        assert_eq!(document.len(), expected.len() as u64);
        let mut streamed = Vec::new();
        document.write_to(&mut streamed).unwrap();
        assert_eq!(streamed, expected.as_bytes());
    }

    #[test]
    fn inserts_deletes_and_replaces_preserve_content() {
        let mut document = Document::from_text("hello world");
        document.apply_edit(TextEdit::insert(5, ", brave")).unwrap();
        assert_document(&document, "hello, brave world");
        document
            .apply_edit(TextEdit::new(0, 5, "Hi".as_bytes().to_vec()))
            .unwrap();
        assert_document(&document, "Hi, brave world");
        document
            .apply_edit(TextEdit::new(2, 9, Vec::new()))
            .unwrap();
        assert_document(&document, "Hi world");
    }

    #[test]
    fn insertion_at_document_boundaries_and_empty_document() {
        let mut empty = Document::from_text("");
        empty.apply_edit(TextEdit::insert(0, "start")).unwrap();
        empty
            .apply_edit(TextEdit::insert(empty.len(), " end"))
            .unwrap();
        assert_document(&empty, "start end");
        empty
            .apply_edit(TextEdit::new(0, empty.len(), Vec::new()))
            .unwrap();
        assert_document(&empty, "");
        empty.undo().unwrap();
        assert_document(&empty, "start end");
    }

    #[test]
    fn rejects_edits_that_split_utf8_code_points() {
        let mut document = Document::from_text("a😀b");
        assert!(document.apply_edit(TextEdit::insert(2, "x")).is_err());
        assert!(
            document
                .apply_edit(TextEdit::new(1, 3, Vec::new()))
                .is_err()
        );
        assert_document(&document, "a😀b");
    }

    #[test]
    fn undo_and_redo_restore_each_transaction() {
        let mut document = Document::from_text("abc");
        document.apply_edit(TextEdit::insert(3, "d")).unwrap();
        document
            .apply_edit(TextEdit::new(1, 2, "B".as_bytes().to_vec()))
            .unwrap();
        assert_document(&document, "aBcd");
        document.undo().unwrap();
        assert_document(&document, "abcd");
        document.undo().unwrap();
        assert_document(&document, "abc");
        document.redo().unwrap();
        document.redo().unwrap();
        assert_document(&document, "aBcd");
        document.apply_edit(TextEdit::insert(0, "!")).unwrap();
        assert!(document.redo().unwrap().is_none());
        assert_document(&document, "!aBcd");
    }

    #[test]
    fn reclaims_sources_when_undo_and_clear_undo_drop_their_references() {
        let (source, weak) = test_source("abc");
        let mut document = Document::from_source(Box::new(source));
        document.apply_edit(TextEdit::insert(3, "d")).unwrap();
        assert_eq!(document.sources.len(), 2);
        document.undo().unwrap();
        assert_document(&document, "abc");
        assert_eq!(document.sources.len(), 1);
        assert!(weak.upgrade().is_some());
        document.clear_undo();
        assert_document(&document, "abc");

        // Replace the entire document so the original source has no pieces.
        document
            .apply_edit(TextEdit::new(0, 3, "xyz".as_bytes().to_vec()))
            .unwrap();
        assert!(
            weak.upgrade().is_none(),
            "original source was not reclaimed"
        );
        assert_eq!(document.sources.len(), 1);
        assert_document(&document, "xyz");

        // An empty origin is reclaimed on the first insertion.
        let (empty, empty_weak) = test_source("");
        let mut document = Document::from_source(Box::new(empty));
        document.apply_edit(TextEdit::insert(0, "text")).unwrap();
        assert!(empty_weak.upgrade().is_none());
        assert_eq!(document.sources.len(), 1);
    }

    #[test]
    fn coalesces_adjacent_pieces_from_the_same_source() {
        let mut document = Document::from_text("abcdef");
        document.split_at(3).unwrap();
        assert_eq!(document.pieces.len(), 2);
        document.coalesce_pieces();
        assert_eq!(document.pieces.len(), 1);
        assert_document(&document, "abcdef");
    }

    #[test]
    fn failed_redo_retains_history_and_document_state() {
        let (source, _) = test_source("abc");
        let controls = source.clone();
        let mut document = Document::from_source(Box::new(source));
        document
            .apply_edit(TextEdit::new(1, 2, "B".as_bytes().to_vec()))
            .unwrap();
        document.undo().unwrap();
        assert_document(&document, "abc");
        assert_eq!(document.redo_len(), 1);
        let revision = document.revision();

        controls.fail_reads.store(true, Ordering::SeqCst);
        assert!(document.redo().is_err());
        controls.fail_reads.store(false, Ordering::SeqCst);
        assert_document(&document, "abc");
        assert_eq!(document.revision(), revision);
        assert_eq!(document.redo_len(), 1);
        assert_eq!(document.undo_len(), 0);

        assert!(document.redo().unwrap().is_some());
        assert_document(&document, "aBc");
        assert_eq!(document.redo_len(), 0);
        assert_eq!(document.undo_len(), 1);
    }

    #[test]
    fn crlf_detection_uses_byte_beyond_sample_boundary() {
        let mut bytes = vec![b'a'; 64 * 1024 - 1];
        bytes.extend_from_slice(b"\r\nb");
        assert_eq!(
            Document::from_bytes(bytes).unwrap().detect_newline_style(),
            NewlineStyle::Crlf
        );

        let mut bytes = vec![b'a'; 64 * 1024 - 1];
        bytes.extend_from_slice(b"\rb");
        assert_eq!(
            Document::from_bytes(bytes).unwrap().detect_newline_style(),
            NewlineStyle::Cr
        );
    }

    #[test]
    fn origin_hooks_default_to_none_and_retain_origin_source() {
        let plain = Document::from_text("plain");
        assert_eq!(plain.origin_id(), None);
        assert_eq!(plain.origin_fingerprint(), None);

        let source = Arc::new(TestSourceInner {
            source: HeapSource::new("original".as_bytes().to_vec()).unwrap(),
            fail_reads: AtomicBool::new(false),
            origin_id: Some("/example/document.txt".to_owned()),
            origin_fingerprint: Some("device:inode:size:mtime:hash".to_owned()),
        });
        let weak = Arc::downgrade(&source);
        let mut document = Document::from_source(Box::new(source));
        assert_eq!(document.origin_id(), Some("/example/document.txt"));
        assert_eq!(
            document.origin_fingerprint(),
            Some("device:inode:size:mtime:hash")
        );
        document
            .apply_edit(TextEdit::new(0, 8, "replacement".as_bytes().to_vec()))
            .unwrap();
        assert!(weak.upgrade().is_some());
        assert_eq!(document.origin_id(), Some("/example/document.txt"));
        assert_eq!(
            document.origin_fingerprint(),
            Some("device:inode:size:mtime:hash")
        );
        document.set_origin(
            "/example/saved.txt".to_owned(),
            "new-fingerprint".to_owned(),
        );
        document
            .apply_edit(TextEdit::new(0, 11, "saved".as_bytes().to_vec()))
            .unwrap();
        assert_eq!(document.origin_id(), Some("/example/saved.txt"));
        assert_eq!(document.origin_fingerprint(), Some("new-fingerprint"));
        assert_document(&document, "saved");
    }

    #[test]
    fn dirty_state_tracks_saved_revision() {
        let mut document = Document::from_text("saved");
        assert!(!document.is_dirty());
        document.apply_edit(TextEdit::insert(5, "!")).unwrap();
        assert!(document.is_dirty());
        document.mark_saved();
        assert!(!document.is_dirty());
        document.undo().unwrap();
        assert!(document.is_dirty());
    }

    #[test]
    fn edit_size_overflow_is_rejected_before_mutation() {
        let mut document = Document::from_source(Box::new(SyntheticSource));
        let pieces = document.pieces.clone();
        let revision = document.revision();

        let error = document
            .apply_edit(TextEdit::insert(u64::MAX, "x"))
            .unwrap_err();

        assert!(matches!(
            error,
            DocumentError::SizeOverflow {
                offset: u64::MAX,
                replacement_len: 1,
            }
        ));
        assert_eq!(document.len(), u64::MAX);
        assert_eq!(document.revision(), revision);
        assert_eq!(document.saved_revision, revision);
        assert_eq!(document.pieces, pieces);
        assert_eq!(document.sources.len(), 1);
        assert_eq!(document.undo_len(), 0);
        assert_eq!(document.redo_len(), 0);
        assert!(!document.is_dirty());
    }

    #[test]
    fn edit_size_at_u64_max_is_accepted_and_supports_undo_redo() {
        let mut document = Document::from_source(Box::new(SyntheticSource));
        let outcome = document
            .apply_edit(TextEdit::new(u64::MAX - 1, u64::MAX, Vec::new()))
            .unwrap();
        assert_eq!(outcome.old_len, 1);
        assert_eq!(outcome.new_len, u64::MAX - 1);

        let outcome = document.undo().unwrap().unwrap();
        assert_eq!(outcome.old_len, 0);
        assert_eq!(outcome.new_len, u64::MAX);

        let outcome = document.redo().unwrap().unwrap();
        assert_eq!(outcome.old_len, 1);
        assert_eq!(outcome.new_len, u64::MAX - 1);
        assert_eq!(document.undo_len(), 1);
        assert_eq!(document.redo_len(), 0);
    }

    #[test]
    fn undo_and_redo_reject_size_overflow_without_changing_history() {
        let mut document = Document::from_source(Box::new(SyntheticSource));
        let overflowing_inverse = TextEdit::insert(u64::MAX, "x");
        document
            .undo
            .record(TextEdit::insert(0, "x"), overflowing_inverse.clone());
        let pieces = document.pieces.clone();
        let revision = document.revision();

        assert!(matches!(
            document.undo().unwrap_err(),
            DocumentError::SizeOverflow {
                offset: u64::MAX,
                replacement_len: 1,
            }
        ));
        assert_eq!(document.undo_len(), 1);
        assert_eq!(document.redo_len(), 0);
        assert_eq!(document.len(), u64::MAX);
        assert_eq!(document.revision(), revision);
        assert_eq!(document.pieces, pieces);

        document.undo.pop_undo();
        document.undo.push_redo(overflowing_inverse);
        assert!(matches!(
            document.redo().unwrap_err(),
            DocumentError::SizeOverflow {
                offset: u64::MAX,
                replacement_len: 1,
            }
        ));
        assert_eq!(document.undo_len(), 0);
        assert_eq!(document.redo_len(), 1);
        assert_eq!(document.len(), u64::MAX);
        assert_eq!(document.revision(), revision);
        assert_eq!(document.pieces, pieces);
    }

    #[test]
    fn undo_limit_is_explicit_and_preserves_document() {
        let mut document = Document::from_text("abc");
        document.set_undo_limit(2);
        let error = document
            .apply_edit(TextEdit::insert(3, "long"))
            .unwrap_err();
        assert!(matches!(error, DocumentError::UndoLimit { limit: 2 }));
        assert_document(&document, "abc");
    }

    #[test]
    fn detects_newline_styles() {
        assert_eq!(
            Document::from_text("a\nb").detect_newline_style(),
            NewlineStyle::Lf
        );
        assert_eq!(
            Document::from_text("a\r\nb").detect_newline_style(),
            NewlineStyle::Crlf
        );
        assert_eq!(
            Document::from_text("a\rb").detect_newline_style(),
            NewlineStyle::Cr
        );
        assert_eq!(
            Document::from_text("a\r\nb\nc").detect_newline_style(),
            NewlineStyle::Mixed
        );
    }

    #[test]
    fn randomized_edits_match_string_reference() {
        let mut document = Document::from_text("");
        let mut expected = String::new();
        let mut state = 0x4f58_4544_4954_4f52u64;
        for step in 0..600 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let boundaries: Vec<usize> = expected
                .char_indices()
                .map(|(index, _)| index)
                .chain(std::iter::once(expected.len()))
                .collect();
            let start = boundaries[(state as usize >> 8) % boundaries.len()];
            let end = boundaries[(state as usize >> 24) % boundaries.len()];
            let (start, end) = (start.min(end), start.max(end));
            let replacements = ["", "x", "😀", "\n", "汉", "abc"];
            let replacement = replacements[(state as usize >> 40) % replacements.len()];
            document
                .apply_edit(TextEdit::new(
                    start as u64,
                    end as u64,
                    replacement.as_bytes().to_vec(),
                ))
                .unwrap();
            expected.replace_range(start..end, replacement);
            assert_document(&document, &expected);

            if step % 17 == 0 {
                document.undo().unwrap();
                document.redo().unwrap();
                assert_document(&document, &expected);
            }
        }
    }

    #[test]
    fn anchor_mapping_respects_boundary_bias() {
        let edit = TextEdit::new(5, 8, "XYZ".as_bytes().to_vec());
        assert_eq!(Document::from_text("").map_offset(4, &edit, Bias::Left), 4);
        assert_eq!(Document::from_text("").map_offset(5, &edit, Bias::Left), 5);
        assert_eq!(Document::from_text("").map_offset(5, &edit, Bias::Right), 8);
        assert_eq!(Document::from_text("").map_offset(9, &edit, Bias::Left), 9);
    }
}
