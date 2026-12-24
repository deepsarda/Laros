//! The words that other languages write before a declaration, where Laros has none: `private`,
//! `static` and `async`, as in `private static function void save() { … }`.
//!
//! They are one error, which says to leave them out, in an error node of their own, and what they
//! stand before is read as ever. Where that isn't Laros's either, like `private const f = () => 1`,
//! its own error is about them too. A name is such a word only with a declaration after it on its
//! line, so a value called `static` reads like any other.

use laros_diagnostics::NoteId;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::dispatch::is_declaration_at;
use crate::parser::decls::foreign_words::declaration_at;
use crate::parser::foreign::{is_declaring_word, is_word_before_a_declaration, report_word};
use crate::parser::stmt;

/// How many words before a declaration are read with it: more than anyone writes. Each is looked at
/// from every one before it, so without a limit a long line of nothing but them would take the
/// square of its length.
pub(crate) const MOST_WORDS: usize = 16;

/// How many words of other languages stand at the cursor before a `function`, on its line.
pub(crate) fn words_before_function(p: &mut Parser<'_>) -> usize {
    words_before(p, 0, is_function_at)
}

/// How many stand before a declaration that only a file's top level holds. A record with such words
/// is another language's where its fields stand in parentheses, `public record Point(int x)`, and
/// the one error is about all of it.
pub(crate) fn words_before_declaration(p: &mut Parser<'_>) -> usize {
    let count = words_before(p, 0, is_declaration_at);
    if count > 0 && stmt::at_foreign_type(p) {
        return 0;
    }
    count
}

/// How many stand before a constant that keeps a function or takes a value apart. Before any other
/// one they're [read with it](crate::parser::foreign::pair_at).
pub(crate) fn words_before_constant(p: &mut Parser<'_>) -> usize {
    words_before(p, 0, stmt::is_constant_of_javascript_at)
}

/// How many stand before a value that only a body or a store declares: `private mut number n = 1`.
pub(super) fn words_before_value_of_a_body(p: &mut Parser<'_>) -> usize {
    words_before(p, 0, |p, n| {
        p.nth(n) == SyntaxKind::KW_MUT || stmt::contextual_stmt_from(p, n).is_some()
    })
}

/// How many stand at lookahead token `n` before what keeps a function in JavaScript: a `function`,
/// or a `const`, `let` or `var`.
pub(super) fn words_before_kept_function(p: &mut Parser<'_>, n: usize) -> usize {
    words_before(p, n, |p, n| is_function_at(p, n) || is_declaring_word(p, n))
}

/// How many stand at lookahead token `n` before any declaration that Laros has a word for.
pub(super) fn words_before_any(p: &mut Parser<'_>, n: usize) -> usize {
    words_before(p, n, |p, n| is_function_at(p, n) || is_declaration_at(p, n))
}

/// Takes the words at the cursor before a `function` on their line.
pub(crate) fn refuse_words_before_function(p: &mut Parser<'_>) {
    let count = words_before_function(p);
    refuse_words(p, count);
}

/// Takes the words at the cursor before what a file's top level declares, or before its `export`.
pub(super) fn refuse_words_before_item(p: &mut Parser<'_>) {
    let mut count = words_before_declaration(p);
    if count == 0 {
        count = words_before(p, 0, |p, n| {
            matches!(
                p.nth(n),
                SyntaxKind::KW_FUNCTION | SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE
            )
        });
    }
    refuse_words(p, count);
}

/// Takes the words at the cursor before a `function` on their line where a value goes, as in
/// `x = async function () { }`, and returns whether there were any. They're part of the function's own
/// error.
pub(crate) fn skip_words_before_function(p: &mut Parser<'_>) -> bool {
    let count = words_before_function(p);
    if count > 0 {
        take_words(p, count);
    }
    count > 0
}

/// How many words of other languages stand from lookahead token `start` before one that `declares`,
/// all on one line, or 0.
fn words_before(
    p: &mut Parser<'_>,
    start: usize,
    declares: fn(&mut Parser<'_>, usize) -> bool,
) -> usize {
    for n in start..start + MOST_WORDS {
        let is_word = p.nth(n) == SyntaxKind::NAME && is_word_before_a_declaration(p.nth_text(n));
        if !is_word || p.nth_break_before(n + 1) {
            break;
        }
        if declares(p, n + 1) {
            return n + 1 - start;
        }
    }
    0
}

fn is_function_at(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::KW_FUNCTION
}

/// Takes `count` words at the cursor with their one error, which writes the declaration after them
/// without them.
fn refuse_words(p: &mut Parser<'_>, count: usize) {
    if count == 0 {
        return;
    }
    let written = p.current_range().cover(p.nth_range(count - 1));
    let waits = count == 1 && p.at_contextual_kw("async") && is_function_at(p, 1);
    let instead = if waits {
        NoteId::TheFunctionWithoutIt
    } else {
        NoteId::TheDeclarationWithoutIt
    };
    let example = declaration_at(p, count);
    report_word(p, written, instead, example);
    take_words(p, count);
    p.note_refused_words();
}

/// Takes `count` words at the cursor in one error node.
fn take_words(p: &mut Parser<'_>, count: usize) {
    let err = p.start();
    for _ in 0..count {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
}
