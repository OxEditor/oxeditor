use crate::document::TextEdit;

#[derive(Debug, Default)]
pub struct UndoState {
    undo: Vec<UndoEntry>,
    redo: Vec<TextEdit>,
    bytes: u64,
    limit: u64,
}

#[derive(Debug, Clone)]
pub(crate) struct UndoEntry {
    pub(crate) original: TextEdit,
    pub(crate) inverse: TextEdit,
    size: u64,
}

impl UndoState {
    pub fn new(limit: u64) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            bytes: 0,
            limit,
        }
    }

    pub fn limit(&self) -> u64 {
        self.limit
    }

    pub fn set_limit(&mut self, limit: u64) {
        self.limit = limit;
        self.trim();
    }

    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    pub fn record(&mut self, original: TextEdit, inverse: TextEdit) {
        self.redo.clear();
        let size = original.replacement.len() as u64 + inverse.replacement.len() as u64;
        self.undo.push(UndoEntry {
            original,
            inverse,
            size,
        });
        self.bytes += size;
        self.trim();
    }

    pub fn record_after_redo(&mut self, original: TextEdit, inverse: TextEdit) {
        let size = original.replacement.len() as u64 + inverse.replacement.len() as u64;
        self.undo.push(UndoEntry {
            original,
            inverse,
            size,
        });
        self.bytes += size;
        self.trim();
    }

    pub(crate) fn peek_undo(&self) -> Option<UndoEntry> {
        self.undo.last().cloned()
    }

    pub(crate) fn pop_undo(&mut self) -> Option<UndoEntry> {
        let entry = self.undo.pop()?;
        self.bytes = self.bytes.saturating_sub(entry.size);
        Some(entry)
    }

    pub fn push_redo(&mut self, edit: TextEdit) {
        self.redo.push(edit);
    }

    pub(crate) fn peek_redo(&self) -> Option<TextEdit> {
        self.redo.last().cloned()
    }

    pub(crate) fn pop_redo(&mut self) -> Option<TextEdit> {
        self.redo.pop()
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.bytes = 0;
    }

    fn trim(&mut self) {
        while self.bytes > self.limit {
            let Some(entry) = self.undo.first() else {
                break;
            };
            self.bytes = self.bytes.saturating_sub(entry.size);
            self.undo.remove(0);
        }
    }
}
