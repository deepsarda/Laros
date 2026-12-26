//! Words of other languages that stand before a value, which Laros has none of (`S159`): JavaScript's
//! `new`, `typeof` and a lambda's `async`, and Python's `not` (Language specification → Lexical
//! structure → Operators and punctuation).
//!
//! Each word is an ordinary name in Laros, so it's read as an operator only where no valid code has
//! a name: before a value on its line. There it's one error, and the value behind it is read as any
//! other.

use laros_diagnostics::{Code, words::Place};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::expr::foreign_infix::{follows_no_name, infix_word_at};
use crate::parser::expr::pratt::Opened;
use crate::parser::expr::{at_cleanup, lambda};

/// A word that stands before a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PrefixWord {
    /// `new Foo(1)`.
    New,
    /// `typeof c`.
    Typeof,
    /// `not c`.
    Not,
}

/// The word of [`PrefixWord`] at the cursor. Only what no name goes on with may follow: `not (a)` is
/// a call, and `not - 1` a subtraction.
pub(super) fn prefix_word_at(p: &mut Parser<'_>) -> Option<PrefixWord> {
    if !p.at(SyntaxKind::NAME) {
        return None;
    }
    let word = match p.current_text() {
        "new" => PrefixWord::New,
        "typeof" => PrefixWord::Typeof,
        "not" => PrefixWord::Not,
        _ => return None,
    };
    let next = p.nth(1);
    let starts_operand = match next {
        // `mount T x = new cleanup { … }` goes on after a value.
        SyntaxKind::NAME => !at_cleanup(p, 1),
        kind => follows_no_name(kind),
    };
    (starts_operand && !p.nth_break_before(1)).then_some(word)
}

/// Takes `word`, at the cursor, with its error.
pub(super) fn bump_prefix_word(p: &mut Parser<'_>, word: PrefixWord) -> Opened {
    let (written, at) = (p.current_text(), p.current_range());
    let with_class = at.cover(p.nth_range(1));
    let node = p.start();
    match (word, p.nth_text(1)) {
        (PrefixWord::New, "Map") => p.error_of_word("new Map", Place::Before, with_class),
        (PrefixWord::New, "Set") => p.error_of_word("new Set", Place::Before, with_class),
        _ => p.error_of_word(written, Place::Before, at),
    }
    p.bump_remap((word == PrefixWord::Not).then_some(SyntaxKind::BANG));
    match word {
        PrefixWord::New => {
            node.complete(p, SyntaxKind::ERROR);
            Opened::Taken
        }
        PrefixWord::Typeof => Opened::Typeof(node),
        PrefixWord::Not => Opened::Not(node),
    }
}

/// Takes Rust's `&` or `&mut` at the cursor, before a value, as an error node. The lexer reported the `&` as
/// one between two values, since it can't tell the two apart.
pub(super) fn bump_borrow(p: &mut Parser<'_>) {
    let before = p.checkpoint();
    let node = p.start();
    p.bump();
    let sign = p.span_since(before);
    let is_mut = p.at(SyntaxKind::KW_MUT) && !p.current_break_before();
    if is_mut {
        p.bump();
    }
    node.complete(p, SyntaxKind::ERROR);
    let own = sign.and_then(|sign| p.error_since(before, Code::S159, sign));
    if let (Some(own), Some(at)) = (own, p.span_since(before)) {
        let word = if is_mut { "&mut" } else { "&" };
        p.replace_with_word(own, word, Place::Before, at);
    }
}

/// Whether what stands at the cursor, where a statement or an arm's value starts, is one of these
/// words or a name with one after it, and no declaration, as `not c = 1` is.
pub(crate) fn at_foreign_word(p: &mut Parser<'_>) -> bool {
    if lambda::at_async_lambda(p) {
        return true;
    }
    if prefix_word_at(p).is_some() {
        return p.nth(2) != SyntaxKind::EQ || p.nth_break_before(2);
    }
    p.at(SyntaxKind::NAME) && !p.nth_break_before(1) && infix_word_at(p, 1).is_some()
}
