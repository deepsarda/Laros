//! The words that other languages write in front of a declaration, where Laros has none: `private`, `static`
//! and `async`, as in `private static function void save() { … }`, and the ways JavaScript exports.
//!
//! All the words in front of one declaration are one error, with the row of the first, in an error node of
//! their own, and what they stand in front of is read as ever. All but `async` may be names, so one is such a
//! word only with a declaration behind it on its line: a value called `static` reads like any other.

use laros_base::TextRange;
use laros_diagnostics::words::{self, Place, ReadAs};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::dispatch;
use crate::parser::decls::strings::at_string;
use crate::parser::foreign::is_declaring_word;
use crate::parser::stmt;

/// How many words in front of a declaration are read with it: more than anyone writes. Each is looked at
/// from every one before it, so without a limit a long line of nothing but them would take the
/// square of its length.
pub(crate) const MOST_WORDS: usize = 16;

/// How many words of other languages stand at lookahead token `first` in front of a declaration, all on its
/// line, or 0.
pub(crate) fn words_in_front(p: &mut Parser<'_>, first: usize) -> usize {
    words_before(p, first, starts_declaration)
}

/// [`words_in_front`] of what `starts` tells of a lookahead token.
fn words_before(
    p: &mut Parser<'_>,
    first: usize,
    starts: fn(&mut Parser<'_>, usize) -> bool,
) -> usize {
    let count = count_words(p, first);
    if count > 0 && starts(p, first + count) {
        count
    } else {
        0
    }
}

/// How many such words stand at lookahead token `first`, whatever comes behind them.
pub(crate) fn count_words(p: &mut Parser<'_>, first: usize) -> usize {
    let mut n = first;
    while n < first + MOST_WORDS && is_word_in_front(p, n) {
        n += 1;
    }
    n - first
}

/// Whether lookahead token `n` is such a word, with something behind it on its line.
fn is_word_in_front(p: &mut Parser<'_>, n: usize) -> bool {
    matches!(p.nth(n), SyntaxKind::NAME | SyntaxKind::KW_ASYNC)
        && !p.nth_break_before(n + 1)
        && words::row(p.nth_text(n), Place::Declaration)
            .is_some_and(|row| row.row().read_as == ReadAs::Word)
}

/// Whether a declaration starts at lookahead token `n`: one of a file or a body, or a constant of JavaScript.
fn starts_declaration(p: &mut Parser<'_>, n: usize) -> bool {
    matches!(
        p.nth(n),
        SyntaxKind::KW_MUT | SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE
    ) || dispatch::is_any_declaration_at(p, n)
        || stmt::contextual_stmt_from(p, n).is_some()
        || is_declaring_word(p, n)
}

/// Whether a record's field starts at lookahead token `n`, in Laros's order or in TypeScript's.
fn starts_field(p: &mut Parser<'_>, n: usize) -> bool {
    let is_pair = p.nth(n) == SyntaxKind::NAME && p.nth(n + 1) == SyntaxKind::COLON;
    is_pair
        || p.scan_type_lookahead(n)
            .is_some_and(|name| p.nth(name) == SyntaxKind::NAME && !p.nth_break_before(name))
}

/// Takes the words at the cursor that stand in front of a declaration, if there are any, with their one error.
pub(crate) fn refuse_words_in_front(p: &mut Parser<'_>) {
    refuse_words_before(p, starts_declaration);
}

/// [`refuse_words_in_front`] of a record's field: `readonly string id`.
pub(super) fn refuse_words_before_field(p: &mut Parser<'_>) {
    refuse_words_before(p, starts_field);
    refuse_mut_before_field(p);
}

/// Takes the `mut` of a variable in front of a field or a variable of `env`, with its error.
pub(super) fn refuse_mut_before_field(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::KW_MUT) && starts_field(p, 1) {
        p.error_leftover_here();
        p.bump_as_error();
    }
}

fn refuse_words_before(p: &mut Parser<'_>, starts: fn(&mut Parser<'_>, usize) -> bool) {
    let count = words_before(p, 0, starts);
    if count > 0 {
        let first = p.current_range();
        refuse_words(p, &p.text()[first], first, count);
    }
}

/// Takes `count` words at the cursor with the error of `word`, which starts at `first`.
pub(super) fn refuse_words(p: &mut Parser<'_>, word: &str, first: TextRange, count: usize) {
    let all = first.cover(p.nth_range(count - 1));
    p.error_of_word(word, Place::Declaration, all);
    take_words(p, count);
}

/// Takes `count` words at the cursor in one error node.
pub(crate) fn take_words(p: &mut Parser<'_>, count: usize) {
    let err = p.start();
    for _ in 0..count {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
}

/// Takes a `default` at the cursor, after the `export` at `export` on its line, with the words behind it, and
/// returns whether one stood there. A `.` behind it makes it a package's name, whose type a constant has.
pub(super) fn refuse_default(p: &mut Parser<'_>, export: TextRange) -> bool {
    let is_one =
        p.at_contextual_kw("default") && !p.current_break_before() && p.nth(1) != SyntaxKind::DOT;
    if is_one {
        let count = 1 + words_in_front(p, 1);
        refuse_words(p, "export default", export, count);
    }
    is_one
}

/// Skips the names that JavaScript lists after the `export` at `export`, `{ a, b }`, `type { A }` or `*`, up to
/// the file they come from, with their one error, and returns whether there were any.
pub(super) fn refuse_export_list(p: &mut Parser<'_>, export: TextRange) -> bool {
    let list = usize::from(p.at_contextual_kw("type"));
    let word = match p.nth(list) {
        SyntaxKind::L_BRACE => "export { … }",
        SyntaxKind::STAR => "export * from",
        _ => return false,
    };
    let from = p.checkpoint();
    while !p.at_line_item_end() && !at_string(p, 0) {
        p.skip_construct();
    }
    let Some(names) = p.span_since(from) else {
        return false; // on the line below
    };
    p.error_of_word(word, Place::Declaration, export.cover(names));
    true
}
