//! The arms of a `match` whose `{` is missing. That's one mistake however many arms there are, and
//! its error stands where the `{` goes, so the arms are still read as the `match`'s, up to the `}` they
//! were written with. The bodies of an `if` and of a loop are [read so too](crate::parser::stmt).

use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::parser::expr::arms::{
    directly_in_arms, is_arm_and_no_statement, parse_match_arm, stray_arm_comma,
};
use crate::parser::expr::foreign_arms;
use crate::parser::expr::spare_braces::take_spare_braces;
use crate::parser::lines::LineItems;
use crate::parser::stmt::StmtList;
use crate::parser::{Nest, Parser, expected_found, token};

/// Whether a `:` stands at the cursor where the `{` of the arms goes, as in Python.
pub(super) fn at_colon_for_brace(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::COLON) && !p.current_break_before()
}

/// Skips the `:` [in place of the `{`](at_colon_for_brace), with one error unless that `is_said`.
pub(super) fn skip_colon(p: &mut Parser<'_>, is_said: bool) {
    let err = p.start();
    if !is_said {
        let found = p.found();
        p.error_here(Code::S020, expected_found(token("{"), found, true));
    }
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// Reads the arms at the cursor, straight after a `match`'s header, if one starts there. Their blocks
/// hold statements of `list`.
///
/// Where the `match` is itself an arm's, the arm on the line below may be the next one of those
/// around it. There, only a line indented further than the header's holds one of its own.
pub(super) fn parse_unopened_arms(p: &mut Parser<'_>, list: StmtList) {
    let Some(header) = p.last_token_range() else {
        return;
    };
    let header_indent = p.line_indent_width(header.start().into());
    let in_an_arm = directly_in_arms(p);
    let goes_on = |p: &mut Parser<'_>| {
        let here = p.current_token_start();
        let may_be_own =
            !in_an_arm || !p.current_break_before() || p.line_indent_width(here) > header_indent;
        may_be_own && (foreign_arms::starts_at(p, 0) || is_arm_and_no_statement(p, 0))
    };
    if !goes_on(p) {
        return;
    }
    let _ = p.nested(Nest::Block, |p| {
        p.leave_level_unopened();
        p.arm_lists.push(p.nest.len());
        let mut lines = LineItems::default();
        loop {
            let before = p.checkpoint();
            let item = lines.start(p);
            parse_match_arm(p, list);
            let failed = p.found_mistake_since(before);
            lines.finish(p, item, NoteId::AnotherArm);
            if p.at(SyntaxKind::COMMA) {
                stray_arm_comma(p, !failed, lines.after_clean_item());
                lines.separated();
            }
            if !p.consumed_since(before) || !goes_on(p) {
                break;
            }
        }
        p.arm_lists.pop();
        if at_own_close(p) {
            p.bump();
        }
    });
}

/// Whether the `}` at the cursor closes the arms, whose `{` is missing, and not the braces around the
/// `match`. Those can't close before a bracket or an element in them does. On a line of its own the
/// `}` is indented further than the line of their `{`. Behind an arm, or indented as that line is, it's
/// one that they [don't need](take_spare_braces).
fn at_own_close(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::R_BRACE) {
        return false;
    }
    // The innermost level is the arms' own.
    let around = p.nest.iter().rev().nth(1).copied();
    let around = around.filter(|open| open.nest.close() == Some(SyntaxKind::R_BRACE));
    let here = p.current_token_start();
    let here = p.line_indent_width(here);
    let around = around.map(|open| p.line_indent_width(open.at.start().into()));
    // It has no `{`, so it counts as spare wherever it stands.
    let is_spare = take_spare_braces(p, 1);
    match around {
        None => true,
        Some(around) if p.current_break_before() => here > around || (here == around && is_spare),
        Some(_) => is_spare,
    }
}
