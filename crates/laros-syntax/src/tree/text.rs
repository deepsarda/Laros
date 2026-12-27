//! The text of a node, read from its tokens without copying.

use std::fmt;
use std::sync::Arc;

use super::GreenRoot;

/// A node's text. Compares equal to a `&str` with the same text.
#[derive(Clone)]
pub struct SyntaxText {
    // Field order is drop order: rowan's text holds a red node, which must go before the
    // root it may be the last to read.
    raw: rowan::SyntaxText,
    // Never read: the text may be the last to hold the tree, which only its root frees at any depth.
    _keep: Arc<GreenRoot>,
}

impl SyntaxText {
    pub(super) fn new(raw: rowan::SyntaxText, keep: &Arc<GreenRoot>) -> Self {
        Self {
            raw,
            _keep: Arc::clone(keep),
        }
    }

    #[must_use]
    pub fn contains_char(&self, c: char) -> bool {
        self.raw.contains_char(c)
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

impl PartialEq<&str> for SyntaxText {
    fn eq(&self, other: &&str) -> bool {
        self.raw == *other
    }
}
