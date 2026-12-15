use unicode_segmentation::UnicodeSegmentation;

/// A stable document position with a bias for mappings across an edit boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    pub offset: u64,
    pub bias: Bias,
}

impl Anchor {
    pub const fn new(offset: u64) -> Self {
        Self {
            offset,
            bias: Bias::Right,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bias {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub anchor: Anchor,
    pub active: Anchor,
}

impl Selection {
    pub const fn new() -> Self {
        Self::collapsed(0)
    }

    pub const fn collapsed(offset: u64) -> Self {
        let anchor = Anchor::new(offset);
        Self {
            anchor,
            active: anchor,
        }
    }

    pub fn range(self) -> (u64, u64) {
        (
            self.anchor.offset.min(self.active.offset),
            self.anchor.offset.max(self.active.offset),
        )
    }

    pub fn is_collapsed(self) -> bool {
        self.anchor.offset == self.active.offset
    }
}

impl Default for Selection {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns the byte offset after the grapheme containing `offset`.
pub fn next_grapheme_boundary(text: &str, offset: usize) -> Option<usize> {
    if offset >= text.len() || !text.is_char_boundary(offset) {
        return None;
    }
    let relative = text[offset..]
        .grapheme_indices(true)
        .nth(1)
        .map(|(index, _)| offset + index);
    Some(relative.unwrap_or(text.len()))
}

/// Returns the byte offset before the grapheme containing `offset`.
pub fn previous_grapheme_boundary(text: &str, offset: usize) -> Option<usize> {
    if offset > text.len() || !text.is_char_boundary(offset) {
        return None;
    }
    if offset == 0 {
        return Some(0);
    }
    Some(
        text[..offset]
            .grapheme_indices(true)
            .next_back()
            .map(|(index, _)| index)
            .unwrap_or(0),
    )
}
