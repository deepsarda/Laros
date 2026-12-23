//! Printing the code a syntax error quotes, so its message can be printed with no database
//! at hand (Compiler → 12. Diagnostics → How a message's text is put together).
//!
//! A syntax error names the code it's about by an [`Anchor::Syntax`] range, never by its
//! words: the range's text is printed when the message is. A [`Parse`] prints it from its
//! tree, with trivia left out, the way every quote is printed; a [`TokenList`] prints the same,
//! for the many quotes of one file; a [`TextSource`] prints it from the text alone, for what
//! only the lexer has seen.

use std::sync::Arc;

use laros_base::{FilePath, TextRange, TextSize};
use laros_diagnostics::{Anchor, Source};

use crate::{Parse, SyntaxElement, SyntaxKind};

/// A quote of the code in `range`, put together from the tokens there, pushed in text order.
///
/// Its trivia is left out: a comment or a line break inside it never reaches the message, and
/// spaces and line breaks between two tokens print as one space. A range inside one token or
/// piece of trivia (an escape in a string, a stray character, a refused comment's opening)
/// prints as its text, and one that cuts a character in two as nothing.
struct Quote {
    range: TextRange,
    code: String,
    /// Whether space stands between the last token printed and the next.
    spaced: bool,
}

impl Quote {
    const fn of(range: TextRange) -> Self {
        Self {
            range,
            code: String::new(),
            spaced: false,
        }
    }

    /// Adds the token or piece of trivia of `kind` that spans `at` and reads `text`.
    fn push(&mut self, kind: SyntaxKind, at: TextRange, text: &str) {
        if kind.is_trivia() && !at.contains_range(self.range) {
            // Only the space between tokens prints, as one space: a comment, even one with
            // spaces in it, prints as nothing.
            self.spaced |= !self.code.is_empty()
                && matches!(kind, SyntaxKind::WHITESPACE | SyntaxKind::NEWLINE);
            return;
        }
        let Some(inside) = at.intersect(self.range) else {
            return;
        };
        if std::mem::take(&mut self.spaced) {
            self.code.push(' ');
        }
        let inside = std::ops::Range::<usize>::from(inside - at.start());
        self.code.push_str(text.get(inside).unwrap_or_default());
    }
}

/// Every token of a file, trivia included, to quote its code from however often.
///
/// A quote needs the first token in its range, and a walk down the tree finds it in as many steps
/// as the code there is nested. A file with an error at each level of `((((…` has as many quotes
/// as levels, so there those walks take time that grows with the square of its length. Here the
/// token is found by its place in the list, whatever the nesting.
#[derive(Debug, Clone)]
pub struct TokenList {
    text: Arc<str>,
    /// Each token's kind and where it ends, in text order. It starts where the one before ends.
    tokens: Arc<[(TextSize, SyntaxKind)]>,
}

impl TokenList {
    /// The tokens of `parse`, the parse of `text`.
    #[must_use]
    pub fn new(parse: &Parse, text: Arc<str>) -> Self {
        let root = parse.syntax();
        debug_assert_eq!(root.text_range().len(), TextSize::of(&*text));
        let tokens = root
            .descendants_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .map(|token| (token.text_range().end(), token.kind()))
            .collect();
        Self { text, tokens }
    }

    /// The code in `range`, as [`Parse`] quotes it, or `None` when the file has no such range.
    #[must_use]
    pub fn quote(&self, range: TextRange) -> Option<String> {
        if range.end() > TextSize::of(&*self.text) {
            return None;
        }
        let first = self
            .tokens
            .partition_point(|&(end, _)| end <= range.start());
        let before = first.checked_sub(1).map(|before| self.tokens[before]);
        let mut start = before.map_or_else(TextSize::default, |(end, _)| end);
        let mut quote = Quote::of(range);
        for &(end, kind) in &self.tokens[first..] {
            if start >= range.end() {
                break;
            }
            let at = TextRange::new(start, end);
            quote.push(kind, at, &self.text[at]);
            start = end;
        }
        Some(quote.code)
    }
}

/// A [`Source`] over one file's text: a syntax anchor in it quotes its text as written.
#[derive(Debug, Clone, Copy)]
pub struct TextSource<'a> {
    file: &'a FilePath,
    text: &'a str,
}

impl<'a> TextSource<'a> {
    /// The source of `file`, whose text is `text`.
    #[must_use]
    pub const fn new(file: &'a FilePath, text: &'a str) -> Self {
        Self { file, text }
    }
}

impl Source for TextSource<'_> {
    fn quote(&self, anchor: &Anchor) -> Option<String> {
        let (Anchor::Syntax { file, range } | Anchor::Text { file, range }) = anchor else {
            return None;
        };
        if file != self.file {
            return None;
        }
        self.text
            .get(std::ops::Range::<usize>::from(*range))
            .map(str::to_owned)
    }
}

/// A parse quotes a syntax anchor in its own file from its tree. To quote many from one file, a
/// [`TokenList`] is faster.
impl Source for Parse {
    fn quote(&self, anchor: &Anchor) -> Option<String> {
        let Anchor::Syntax { file, range } = anchor else {
            return None;
        };
        if file != self.file() {
            return None;
        }
        let root = self.syntax();
        if !root.text_range().contains_range(*range) {
            return None;
        }
        // An empty range has no first byte, and quotes nothing.
        let first_byte =
            (!range.is_empty()).then(|| TextRange::at(range.start(), TextSize::new(1)));
        let mut next = first_byte.and_then(|byte| root.covering_element(byte).into_token());
        let mut quote = Quote::of(*range);
        while let Some(token) = next
            && token.text_range().start() < range.end()
        {
            quote.push(token.kind(), token.text_range(), token.text());
            next = token.next_token();
        }
        Some(quote.code)
    }
}
