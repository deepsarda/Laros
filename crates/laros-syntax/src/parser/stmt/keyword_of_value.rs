//! A keyword spelled wrong where a value starts, as in `number n = iff (a) { 1 } else { 2 }`, and
//! another language's `switch` there (Language specification → Statements → Statements of other
//! languages).
//!
//! As [where a statement starts](super::misspelled), it's a misspelling only when what follows it is
//! the keyword's: parentheses and a block, or the branches of an `if` without braces. It's one error
//! at the word, which is then read as the keyword. **A name that the file declares or imports is the
//! person's own**: a block after a call of it has the error of any such call.

use crate::SyntaxKind;
use crate::parser::expr::{
    at_cleanup, is_name_of_file, parse_match_expr, parse_match_with_foreign_arms,
};
use crate::parser::stmt::block_below::start_with_pattern;
use crate::parser::stmt::misspelled::{
    Shape, has_behind, is_apart_from_next, may_misspell, nearest, read_as, starts_value_after_word,
};
use crate::parser::stmt::{borrowed, parens};
use crate::parser::{CompletedMarker, Parser};

/// The keywords with a header that a value starts with.
const KEYWORDS: [&str; 5] = ["if", "match", "every", "after", "everyFrame"];

/// Reads the word at the cursor, where a value starts, as the keyword it misspells, with its one
/// error, if only that keyword has what follows it.
pub(crate) fn read_misspelled_keyword_of_value(p: &mut Parser<'_>) {
    let Some(written) = word_before_parens(p) else {
        return;
    };
    // Nearly every other word stops here, before the text after it is read.
    if nearest(written, KEYWORDS).is_none() || !may_misspell(written) {
        return;
    }
    let may_have_block = !is_header_before_body(p);
    let mut possible = Vec::new();
    for keyword in KEYWORDS {
        if (may_have_block && has_behind(p, keyword, Shape::Header))
            || (keyword == "if" && is_before_branch(p))
        {
            possible.push(keyword);
        }
    }
    if let Some(keyword) = nearest(written, possible)
        && !is_name_of_file(p, written)
    {
        read_as(p, keyword);
    }
}

/// Parses another language's `switch` at the cursor, where a value starts, or a misspelling of it, as
/// the `match` it's meant to be. The error at the word is the one: arms that aren't Laros's, like
/// `case 1: b`, are part of it.
pub(crate) fn parse_switch_of_value(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let written = word_before_parens(p)?;
    let is_switch = written == "switch" || nearest(written, ["switch"]).is_some();
    if !is_switch
        || is_header_before_body(p)
        || !parens::parens_then_brace(p, 1)
        || is_name_of_file(p, written)
    {
        return None;
    }
    borrowed::report_switch(p)?;
    let has_laros_arms =
        parens::next_after(p, 1).is_some_and(|open| start_with_pattern(p, open.start));
    p.read_word_as(0, "match");
    Some(if has_laros_arms {
        parse_match_expr(p)
    } else {
        parse_match_with_foreign_arms(p)
    })
}

/// The name at the cursor, when a `(` follows it on its line.
fn word_before_parens<'a>(p: &mut Parser<'a>) -> Option<&'a str> {
    let is_before = p.at(SyntaxKind::NAME)
        && p.nth(1) == SyntaxKind::L_PAREN
        && !p.nth_break_before(1)
        && is_apart_from_next(p, 0);
    is_before.then(|| p.current_text())
}

/// Whether the cursor stands in a statement's header, where a `{` after a call is that statement's.
fn is_header_before_body(p: &Parser<'_>) -> bool {
    p.in_bare_header() || p.in_header_brackets()
}

/// Whether the branch of an `if` stands behind the parentheses after the word at the cursor, without
/// braces: `iff (a) b else c`. No call has another value straight after it, but a `mount` may have its
/// `cleanup { … }` there.
fn is_before_branch(p: &mut Parser<'_>) -> bool {
    let Some(branch) = parens::close_of_parens(p, 1).map(|close| close + 1) else {
        return false;
    };
    !p.nth_break_before(branch) && !at_cleanup(p, branch) && starts_value_after_word(p, branch)
}
