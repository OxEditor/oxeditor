use crate::{Document, DocumentError};

pub const DEFAULT_CHECKPOINT_BYTES: u64 = 64 * 1024;
pub const DEFAULT_CHECKPOINT_LINES: u64 = 256;

const BUILD_CHUNK_BYTES: usize = 256 * 1024;
const QUERY_CHUNK_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineCol {
    /// One-based line number.
    pub line: u64,
    /// One-based Unicode scalar-value column.
    pub column: u64,
}

#[derive(Debug, Clone, Copy)]
struct Checkpoint {
    offset: u64,
    line: u64,
}

/// Sparse line index. Checkpoints bound the work needed for distant line/column queries.
#[derive(Debug, Clone)]
pub struct LineIndex {
    checkpoints: Vec<Checkpoint>,
    document_len: u64,
    document_revision: u64,
}

impl LineIndex {
    /// Builds an index, returning an error if any part of the document cannot be read.
    pub fn build(document: &Document) -> Result<LineIndex, DocumentError> {
        Self::build_with(document, DEFAULT_CHECKPOINT_BYTES, DEFAULT_CHECKPOINT_LINES)
    }

    /// Builds an index with custom checkpoint spacing.
    ///
    /// Read failures are returned rather than producing a partial index that could be
    /// mistaken for a current one.
    pub fn build_with(
        document: &Document,
        checkpoint_bytes: u64,
        checkpoint_lines: u64,
    ) -> Result<LineIndex, DocumentError> {
        let checkpoint_bytes = checkpoint_bytes.max(1024);
        let checkpoint_lines = checkpoint_lines.max(1);
        let mut checkpoints = vec![Checkpoint { offset: 0, line: 0 }];
        let mut offset = 0u64;
        let mut line = 0u64;
        let mut checkpoint_offset = 0u64;
        let mut checkpoint_line = 0u64;

        while offset < document.len() {
            let count = (document.len() - offset).min(BUILD_CHUNK_BYTES as u64) as usize;
            let bytes = document.read_range(offset, count as u64)?;
            let mut ends_inside_crlf = false;
            for (index, byte) in bytes.iter().copied().enumerate() {
                let position = offset + index as u64;
                match byte {
                    b'\n' => {
                        line += 1;
                    }
                    b'\r' => {
                        let next_is_lf = bytes.get(index + 1).is_some_and(|next| *next == b'\n')
                            || (index + 1 == count
                                && position + 1 < document.len()
                                && document.byte(position + 1)? == b'\n');
                        ends_inside_crlf = next_is_lf && index + 1 == count;
                        if !next_is_lf {
                            line += 1;
                        }
                    }
                    _ => {}
                }
            }
            offset += count as u64;
            if offset - checkpoint_offset >= checkpoint_bytes
                || line - checkpoint_line >= checkpoint_lines
            {
                let mut boundary = floor_char_boundary(document, offset)?;
                if ends_inside_crlf {
                    // Do not split a CRLF pair: the checkpoint must retain the CR so
                    // queries between the two bytes observe the same newline as EOF.
                    boundary -= 1;
                }
                checkpoints.push(Checkpoint {
                    offset: boundary,
                    line,
                });
                checkpoint_offset = boundary;
                checkpoint_line = line;
            }
        }

        Ok(LineIndex {
            checkpoints,
            document_len: document.len(),
            document_revision: document.revision(),
        })
    }

    pub fn is_current_for(&self, document: &Document) -> bool {
        self.document_len == document.len() && self.document_revision == document.revision()
    }

    pub fn line_col(&self, document: &Document, offset: u64) -> Result<LineCol, DocumentError> {
        if offset > document.len() {
            return Err(DocumentError::OutOfBounds {
                start: offset,
                end: offset,
                len: document.len(),
            });
        }
        if !document.is_char_boundary(offset)? {
            return Err(DocumentError::InvalidBoundary(offset));
        }
        let index = self
            .checkpoints
            .partition_point(|checkpoint| checkpoint.offset <= offset)
            .saturating_sub(1);
        let checkpoint = self.checkpoints[index];
        let mut line = checkpoint.line;
        let mut column = 1u64;
        let mut pending_cr = false;
        let mut read_offset = checkpoint.offset;
        let mut carry_len = 0usize;
        // Leave room for a UTF-8 sequence split across two reads.
        let mut buffer = vec![0u8; QUERY_CHUNK_BYTES + 4];

        while read_offset < offset {
            let count = (offset - read_offset).min(QUERY_CHUNK_BYTES as u64) as usize;
            let bytes = document.read_range(read_offset, count as u64)?;
            buffer[carry_len..carry_len + count].copy_from_slice(&bytes);
            let buffered_len = carry_len + count;
            let (valid_len, incomplete_len) = match std::str::from_utf8(&buffer[..buffered_len]) {
                Ok(_) => (buffered_len, 0),
                Err(error) => match error.error_len() {
                    Some(_) => return Err(DocumentError::InvalidUtf8),
                    None => (error.valid_up_to(), buffered_len - error.valid_up_to()),
                },
            };
            // `valid_up_to` is always a char boundary, including for incomplete input.
            let text = std::str::from_utf8(&buffer[..valid_len])
                .map_err(|_| DocumentError::InvalidUtf8)?;
            for character in text.chars() {
                if pending_cr {
                    pending_cr = false;
                    if character == '\n' {
                        // The LF completes the preceding CRLF newline.
                        line += 1;
                        column = 1;
                        continue;
                    }
                    line += 1;
                    column = 1;
                }
                match character {
                    '\n' => {
                        line += 1;
                        column = 1;
                    }
                    '\r' => pending_cr = true,
                    _ => column += 1,
                }
            }
            buffer.copy_within(valid_len..buffered_len, 0);
            carry_len = incomplete_len;
            read_offset += count as u64;
        }
        if carry_len != 0 {
            return Err(DocumentError::InvalidUtf8);
        }
        if pending_cr {
            // A query ending between CR and LF observes the CR as a standalone newline.
            line += 1;
            column = 1;
        }
        Ok(LineCol {
            line: line + 1,
            column,
        })
    }
}

fn floor_char_boundary(document: &Document, mut offset: u64) -> Result<u64, DocumentError> {
    while offset > 0 && offset < document.len() && matches!(document.byte(offset)?, 0x80..=0xbf) {
        offset -= 1;
    }
    Ok(offset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::TextEdit;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn reports_lines_and_unicode_columns_for_all_newline_styles() {
        for text in ["a\nbc\n", "a\r\nbc\r\n", "a\rbc\r", "a\r\nb\nc\r"] {
            let document = Document::from_text(text);
            let index = LineIndex::build(&document).unwrap();
            for offset in 0..=text.len() {
                if !text.is_char_boundary(offset) {
                    continue;
                }
                let prefix = &text[..offset];
                let mut line = 1u64;
                let mut line_start = 0usize;
                let mut chars = prefix.char_indices().peekable();
                while let Some((index, character)) = chars.next() {
                    match character {
                        '\n' => {
                            line += 1;
                            line_start = index + 1;
                        }
                        '\r' if chars.peek().is_none_or(|(_, next)| *next != '\n') => {
                            line += 1;
                            line_start = index + 1;
                        }
                        _ => {}
                    }
                }
                let expected = LineCol {
                    line,
                    column: text[line_start..offset].chars().count() as u64 + 1,
                };
                assert_eq!(
                    index.line_col(&document, offset as u64).unwrap(),
                    expected,
                    "{text:?} at {offset}"
                );
            }
        }
    }

    #[test]
    fn counts_unicode_scalars_not_bytes_in_columns() {
        let document = Document::from_text("a😀汉\nz");
        let index = LineIndex::build(&document).unwrap();
        assert_eq!(
            index.line_col(&document, 1).unwrap(),
            LineCol { line: 1, column: 2 }
        );
        assert_eq!(
            index.line_col(&document, 5).unwrap(),
            LineCol { line: 1, column: 3 }
        );
        assert_eq!(
            index.line_col(&document, 8).unwrap(),
            LineCol { line: 1, column: 4 }
        );
        assert_eq!(
            index.line_col(&document, 9).unwrap(),
            LineCol { line: 2, column: 1 }
        );
        assert_eq!(
            index.line_col(&document, 10).unwrap(),
            LineCol { line: 2, column: 2 }
        );
    }

    #[test]
    fn sparse_checkpoints_match_reference_across_chunk_boundaries() {
        let text = "😀abc\r\n汉x\n".repeat(20_000);
        let document = Document::from_text(&text);
        let index = LineIndex::build_with(&document, 1024, 3).unwrap();
        for offset in [0, 1, 4, 100, 1023, 1024, 4097, 100_000, text.len() as u64] {
            if !text.is_char_boundary(offset as usize) {
                continue;
            }
            let prefix = &text[..offset as usize];
            let line = prefix.bytes().filter(|byte| *byte == b'\n').count() as u64 + 1;
            let line_start = prefix.rfind('\n').map(|index| index + 1).unwrap_or(0);
            let column = text[line_start..offset as usize].chars().count() as u64 + 1;
            assert_eq!(
                index.line_col(&document, offset).unwrap(),
                LineCol { line, column }
            );
        }
        assert!(index.checkpoints.len() > 1);
    }

    #[test]
    fn stale_index_is_detected_after_edit() {
        let mut document = Document::from_text("a\nb");
        let index = LineIndex::build(&document).unwrap();
        assert!(index.is_current_for(&document));
        document.apply_edit(TextEdit::insert(1, "\n")).unwrap();
        assert!(!index.is_current_for(&document));
    }

    #[test]
    fn huge_single_line_eof_uses_bounded_reads() {
        const LEN: u64 = 1_000_000_000;
        // Eight bytes per three Unicode scalar values, without allocating the source.
        const PATTERN: [u8; 8] = *b"a\xf0\x9f\x98\x80\xe6\xb1\x89";
        let source = SyntheticSource::new(LEN, None);
        let max_read = Arc::clone(&source.max_read);
        let document = Document::from_source(Box::new(source));
        // Keep a single checkpoint so line_col must scan the whole line.
        let index = LineIndex::build_with(&document, LEN + 1, LEN + 1).unwrap();
        assert_eq!(index.checkpoints.len(), 1);
        max_read.store(0, Ordering::Relaxed);

        assert_eq!(
            index.line_col(&document, LEN).unwrap(),
            LineCol {
                line: 1,
                column: LEN / PATTERN.len() as u64 * 3 + 1,
            }
        );
        let max_read_after_query = max_read.load(Ordering::Relaxed);
        assert!(
            max_read_after_query <= QUERY_CHUNK_BYTES as u64,
            "maximum query read was {max_read_after_query} bytes"
        );
    }

    #[test]
    fn build_propagates_boundary_and_chunk_read_failures() {
        // The first failure occurs while probing a checkpoint boundary; the second
        // occurs when reading a later chunk, after an earlier checkpoint succeeded.
        for fail_at in [BUILD_CHUNK_BYTES as u64, BUILD_CHUNK_BYTES as u64 + 1] {
            let source = SyntheticSource::new(1024 * 1024, Some(fail_at));
            let document = Document::from_source(Box::new(source));
            assert!(matches!(
                LineIndex::build(&document),
                Err(DocumentError::Io(_))
            ));
        }
    }

    #[test]
    fn crlf_split_across_build_and_query_chunks_is_counted_once() {
        let text = format!("{}\r\nz", "a".repeat(BUILD_CHUNK_BYTES - 1));
        let document = Document::from_text(&text);
        let index = LineIndex::build_with(&document, BUILD_CHUNK_BYTES as u64, u64::MAX).unwrap();
        let cr = (BUILD_CHUNK_BYTES - 1) as u64;
        assert_eq!(index.checkpoints[1].offset, cr);
        assert_eq!(
            index.line_col(&document, cr + 1).unwrap(),
            LineCol { line: 2, column: 1 }
        );
        assert_eq!(
            index.line_col(&document, cr + 2).unwrap(),
            LineCol { line: 2, column: 1 }
        );
        assert_eq!(
            index.line_col(&document, text.len() as u64).unwrap(),
            LineCol { line: 2, column: 2 }
        );
    }

    struct SyntheticSource {
        len: u64,
        fail_at: Option<u64>,
        max_read: Arc<AtomicU64>,
    }

    impl SyntheticSource {
        fn new(len: u64, fail_at: Option<u64>) -> Self {
            Self {
                len,
                fail_at,
                max_read: Arc::new(AtomicU64::new(0)),
            }
        }
    }

    impl crate::document::DocumentSource for SyntheticSource {
        fn len(&self) -> u64 {
            self.len
        }

        fn read_range(&self, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
            if self.fail_at.is_some_and(|fail_at| offset >= fail_at) {
                return Err(std::io::Error::other("injected read failure"));
            }
            self.max_read.fetch_max(buf.len() as u64, Ordering::Relaxed);
            const PATTERN: [u8; 8] = *b"a\xf0\x9f\x98\x80\xe6\xb1\x89";
            let mut written = 0;
            let mut phase = (offset % PATTERN.len() as u64) as usize;
            while written < buf.len() {
                let count = (buf.len() - written).min(PATTERN.len() - phase);
                buf[written..written + count].copy_from_slice(&PATTERN[phase..phase + count]);
                written += count;
                phase = 0;
            }
            Ok(())
        }
    }
}
