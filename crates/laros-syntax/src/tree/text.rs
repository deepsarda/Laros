//! The text of a node, read from its tokens without copying.

use std::fmt;
use std::sync::Arc;

use laros_base::{TextRange, TextSize};

use super::GreenRoot;

/// A node's text, or a range of it. Compares equal to a `str` with the same text.
#[derive(Clone)]
pub struct SyntaxText {
    // Field order is drop order: rowan's text holds a red node, which must go before the
    // root it may be the last to read.
    raw: rowan::SyntaxText,
    keep: Arc<GreenRoot>,
}

impl SyntaxText {
    pub(super) fn new(raw: rowan::SyntaxText, keep: &Arc<GreenRoot>) -> Self {
        Self {
            raw,
            keep: Arc::clone(keep),
        }
    }

    #[must_use]
    pub fn len(&self) -> TextSize {
        self.raw.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }

    #[must_use]
    pub fn contains_char(&self, c: char) -> bool {
        self.raw.contains_char(c)
    }

    /// Where `c` first stands, counted from the start of this text.
    #[must_use]
    pub fn find_char(&self, c: char) -> Option<TextSize> {
        self.raw.find_char(c)
    }

    /// The character at `offset`, counted from the start of this text.
    #[must_use]
    pub fn char_at(&self, offset: TextSize) -> Option<char> {
        self.raw.char_at(offset)
    }

    /// The part of this text in `range`, counted from its start.
    ///
    /// # Panics
    ///
    /// When `range` reaches past this text's end.
    #[must_use]
    pub fn slice(&self, range: TextRange) -> Self {
        Self {
            raw: self.raw.slice(range),
            keep: Arc::clone(&self.keep),
        }
    }

    /// Calls `f` on each token's piece of this text, in order.
    pub fn for_each_chunk<F: FnMut(&str)>(&self, f: F) {
        self.raw.for_each_chunk(f);
    }
}

impl fmt::Debug for SyntaxText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.raw, f)
    }
}

impl fmt::Display for SyntaxText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.raw, f)
    }
}

impl From<SyntaxText> for String {
    fn from(text: SyntaxText) -> Self {
        text.to_string()
    }
}

impl PartialEq for SyntaxText {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

impl Eq for SyntaxText {}

impl PartialEq<str> for SyntaxText {
    fn eq(&self, other: &str) -> bool {
        self.raw == *other
    }
}

impl PartialEq<&str> for SyntaxText {
    fn eq(&self, other: &&str) -> bool {
        self.raw == *other
    }
}

impl PartialEq<SyntaxText> for str {
    fn eq(&self, other: &SyntaxText) -> bool {
        other == self
    }
}

impl PartialEq<SyntaxText> for &str {
    fn eq(&self, other: &SyntaxText) -> bool {
        other == *self
    }
}
