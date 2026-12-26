//! Whether a `<` in code read ahead of the cursor starts a tag (Language specification → Markup →
//! Modes → Where a tag can start, rule 1). The parser itself knows whether it reads a value there.
//!
//! What stands before the `<` tells: a tag starts where a value can, and less-than needs a value on
//! its left. **The token before isn't enough**: after the `)` of `f(a)` a `<` is less-than, and
//! after the one of `if (a)` it's a branch's tag. So a scan tells each token it passes.

use crate::SyntaxKind;
use crate::lexer::WORDS_BEFORE_VALUES;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, CodeTokens, is_tag_after_lt};

/// What a scan has read, as far as that tells whether a tag can start next.
#[derive(Debug)]
pub(super) struct TagStarts {
    /// The kind of the last token: see [`Self::last`].
    before: SyntaxKind,
    /// Whether a value can start next.
    at_value: bool,
    /// The `(`s open, innermost last: whether each has the condition of an `if` or a loop after it.
    parens: Vec<bool>,
}

/// For code read from its start.
impl Default for TagStarts {
    fn default() -> Self {
        Self::after(SyntaxKind::SEMI)
    }
}

impl TagStarts {
    /// For a scan that starts after a token of kind `before`.
    pub(super) const fn after(before: SyntaxKind) -> Self {
        Self {
            before,
            at_value: goes_before_value(before),
            parens: Vec::new(),
        }
    }

    /// Goes on past a token of `kind`. A string is one, by its close.
    pub(super) fn pass(&mut self, kind: SyntaxKind) {
        let is_member = matches!(self.before, SyntaxKind::DOT | SyntaxKind::QUESTION_DOT);
        let kind = if is_member && kind.is_reserved_keyword() {
            SyntaxKind::NAME // `todo.if`
        } else {
            kind
        };
        self.at_value = match kind {
            SyntaxKind::L_PAREN => {
                self.parens.push(matches!(
                    self.before,
                    SyntaxKind::KW_IF | SyntaxKind::KW_FOR | SyntaxKind::KW_WHILE
                ));
                true
            }
            SyntaxKind::R_PAREN => self.parens.pop() == Some(true),
            kind => goes_before_value(kind),
        };
        self.before = kind;
    }

    /// [`Self::pass`] for `token`, which may be a word that has a value after it, like the `of` before a
    /// loop's list or another language's `and`. To the lexer each is a name, but no name stands straight
    /// behind a value on its line. A `not` stands where a value may.
    pub(super) fn pass_token(&mut self, p: &Parser<'_>, token: Ahead) {
        let written = &p.text()[token.start..token.end];
        let is_in_place = if written == "not" {
            !matches!(self.before, SyntaxKind::DOT | SyntaxKind::QUESTION_DOT)
        } else {
            !self.at_value && !token.break_before
        };
        self.pass(if is_in_place && WORDS_BEFORE_VALUES.contains(&written) {
            SyntaxKind::COMMA
        } else {
            CodeTokens::last_kind(token.kind)
        });
    }

    /// The kind of the token passed last. A keyword that names a member, as in `todo.is`, is a name,
    /// so a line may end after it.
    pub(super) const fn last(&self) -> SyntaxKind {
        self.before
    }

    /// Whether a value can start next: a `(` there opens no call's arguments.
    pub(super) const fn at_value(&self) -> bool {
        self.at_value
    }

    /// Whether the `<` that comes next, and ends at byte `at`, starts a tag.
    pub(super) fn starts_tag(&self, p: &Parser<'_>, at: usize) -> bool {
        if self.before == SyntaxKind::QUESTION {
            // JavaScript's `a ? <b>Hi</b> : c`.
            opens_element(p, at)
        } else {
            self.at_value && is_tag_after_lt(p, at)
        }
    }

    /// Whether `token`, which comes next, is the `<` of a tag. On a new line one may start a statement,
    /// whatever stands above it.
    pub(super) fn starts_with(&self, p: &Parser<'_>, token: Ahead) -> bool {
        token.kind == SyntaxKind::LT
            && (self.starts_tag(p, token.end)
                || (token.break_before && is_tag_after_lt(p, token.end)))
    }
}

/// Whether a value can start after a token of `kind`, where that alone tells.
const fn goes_before_value(kind: SyntaxKind) -> bool {
    // Each of these may end a statement, and is no value. Markup is one, but is never compared.
    matches!(
        kind,
        SyntaxKind::KW_RETURN | SyntaxKind::KW_RAISE | SyntaxKind::SLASH_GT
    ) || !kind.can_end_statement()
}

/// Whether the `<` that ends at byte `at`, after a value, opens an element all the same: a name is
/// straight after it, then attributes or the end of a tag, on one line. No value goes on like that,
/// since a value can't be compared twice in a row. But `load()?<Todo>(id)` is a call.
fn opens_element(p: &Parser<'_>, at: usize) -> bool {
    if !is_tag_after_lt(p, at) {
        return false;
    }
    let is_in_name = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':');
    let blanks = [' ', '\t'];
    let mut rest = p.text()[at..].trim_start_matches(is_in_name);
    loop {
        let from = rest.trim_start_matches(blanks);
        let after = from.trim_start_matches(is_in_name);
        let word = &from[..from.len() - after.len()];
        if word.is_empty() {
            return from.starts_with("/>")
                || from.strip_prefix('>').is_some_and(|content| {
                    !content.trim_start_matches(blanks).starts_with(['(', '='])
                });
        }
        if let Some(value) = after.strip_prefix('=') {
            return !value.starts_with(['=', '>']);
        }
        if SyntaxKind::from_keyword(word) != SyntaxKind::NAME {
            return false; // `if (a) load()? <b else c`
        }
        rest = after;
    }
}
