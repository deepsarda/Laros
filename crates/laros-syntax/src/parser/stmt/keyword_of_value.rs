//! A keyword spelled wrong where a value starts, as in `number n = iff (a) { 1 } else { 2 }`, and
//! another language's `switch` there (Language specification → Statements → Statements of other
//! languages).
//!
//! It's one only with parentheses and a block behind it, as no call has them, whatever its name.

use crate::SyntaxKind;
use crate::parser::expr::{parse_match_expr, parse_match_with_foreign_arms};
use crate::parser::stmt::block_below::start_with_pattern;
use crate::parser::stmt::misspelled::{KeywordPlace, nearest, read_misspelled_keyword};
use crate::parser::stmt::{borrowed, parens};
use crate::parser::{CompletedMarker, Parser};

/// Reads the word at the cursor, where a value starts, as the keyword it misspells, with its one
/// error, if parentheses and a block follow it.
pub(crate) fn read_misspelled_keyword_of_value(p: &mut Parser<'_>) {
    if p.nth(1) == SyntaxKind::L_PAREN && !is_header_before_body(p) {
        read_misspelled_keyword(p, KeywordPlace::Value);
    }
}

/// Parses another language's `switch` at the cursor, where a value starts, or a misspelling of it, as
/// the `match` it's meant to be. The error at the word is the one: arms that aren't Laros's, like
/// `case 1: b`, are part of it.
pub(crate) fn parse_switch_of_value(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let misspells = |p: &mut Parser<'_>| {
        p.at(SyntaxKind::NAME)
            && nearest(p.current_text(), ["switch"]).is_some()
            && !is_header_before_body(p)
            && parens::parens_then_brace(p, 1)
    };
    if !p.at(SyntaxKind::KW_SWITCH) && !misspells(p) {
        return None;
    }
    borrowed::report_switch(p)?;
    let has_laros_arms = parens::brace_after(p, 1).is_some_and(|open| start_with_pattern(p, open));
    p.read_word_as("match");
    Some(if has_laros_arms {
        parse_match_expr(p)
    } else {
        parse_match_with_foreign_arms(p)
    })
}

/// Whether the cursor stands in a statement's header, where a `{` after a call is that statement's.
fn is_header_before_body(p: &Parser<'_>) -> bool {
    p.in_bare_header() || p.in_header_brackets()
}
