//! The word that's read as the keyword it misspells.

use laros_base::TextRange;

use crate::parser::Parser;

/// A word that's read as the keyword it misspells. It's known by its place, so it stays when the
/// tokens ahead are read again.
#[derive(Debug, Clone, Copy)]
pub(super) struct MisspelledWord {
    at: TextRange,
    pub(super) keyword: &'static str,
}

impl MisspelledWord {
    /// Whether the token that starts at byte `start` is the word.
    pub(super) fn starts_at(&self, start: usize) -> bool {
        usize::from(self.at.start()) == start
    }

    /// Whether `range` is the word's.
    pub(super) fn is_at(&self, range: TextRange) -> bool {
        self.at == range
    }
}

impl Parser<'_> {
    /// Reads the word at lookahead token `n` as `keyword`, which it misspells: every production meets
    /// the keyword there, and the tree has a token of the keyword's kind with the text as written.
    /// The caller has reported it, and nothing else is said of the word alone.
    pub(crate) fn read_word_as(&mut self, n: usize, keyword: &'static str) {
        let at = self.nth_range(n);
        self.misspelled = Some(MisspelledWord { at, keyword });
        self.drop_lookahead();
    }

    /// Whether the word at `range` is [read as the keyword it misspells](Self::read_word_as), whose
    /// error says how to write it.
    pub(crate) fn is_misspelled(&self, range: TextRange) -> bool {
        self.misspelled.is_some_and(|word| word.is_at(range))
    }
}
