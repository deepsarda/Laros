//! A loop whose item is taken apart where it's declared, as JavaScript, Python, Go and Swift do it:
//! `for (const [name, age] of ages)`, `for i, todo in enumerate(todos)` (Language specification →
//! Statements → Statements of other languages). It's one error, and the names it declares are known
//! in the body.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::parser::ahead::end_on_line;
use crate::parser::foreign::{is_declaring_word, type_in_code_at};
use crate::parser::loop_text::{LoopStart, PairOf, Tokens, is_call_for_pairs, tells_positions};
use crate::parser::parts::{self, Names};
use crate::parser::stmt::bare_for::at_word_before_list;
use crate::parser::stmt::for_loop::{
    at_header_end, header_at, parens_with_one_mistake, parse_of, skip_rest_of_header,
    type_before_name_at,
};
use crate::parser::stmt::foreign_loop::{
    has_list_first, parse_as_one_mistake, report_header, shown_header,
};
use crate::parser::stmt::parens::close_of_parens;
use crate::parser::{HeaderEnd, Parser, expr};

/// How the item of a loop's header is taken apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PartsIn {
    /// In the header's parentheses, with brackets of its own or without: `([a, b] of l)`, `(string
    /// a, number b of l)`.
    Header,
    /// In a header without parentheses: `a, b in l`, or `(a, b) in l`, whose parentheses are the
    /// item's own.
    BareHeader,
    /// Nowhere: it's one item, but Angular's variables tell its position too, and a `let` after the key
    /// may declare more names: `(todo of todos; track $index; let i = $index)`.
    WithPositions,
}

/// Whether the item in the header at the cursor is taken apart, and where it stands. Without the
/// header's parentheses, only two names, brackets after a `const` or before an `of`, or parentheses
/// with an `in` or `of` after them, are for certain: `[a, b]` may be the list. And the header is only
/// what stands on its line then, so the line below holds no item of it.
pub(crate) fn item_taken_apart(p: &mut Parser<'_>) -> Option<PartsIn> {
    let in_parens = p.at(SyntaxKind::L_PAREN);
    if !in_parens && p.current_break_before() {
        return None;
    }
    let header = header_at(p, 0);
    if tells_positions(p, header) {
        return Some(PartsIn::WithPositions);
    }
    let start = usize::from(in_parens);
    let first = start + usize::from(is_declaring_word(p, start));
    let is_apart = match p.nth(first) {
        SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => {
            // `["a", "b"] as x` starts with its list.
            (in_parens && !has_list_first(p, first))
                || first > start
                || parts::list_follows(p, first)
        }
        SyntaxKind::L_PAREN => in_parens && type_in_code_at(p, first).is_none(),
        _ => {
            let name = type_before_name_at(p, first).map_or(first, |ty| ty.end);
            p.nth(name) == SyntaxKind::NAME && p.nth(name + 1) == SyntaxKind::COMMA
        }
    };
    if !is_apart {
        return None;
    }
    let is_items_own =
        in_parens && close_of_parens(p, 0).is_some_and(|close| at_word_before_list(p, close + 1));
    Some(if in_parens && !is_items_own {
        PartsIn::Header
    } else {
        PartsIn::BareHeader
    })
}

/// A loop, as `start` says, whose item is taken apart as `parts_in` says, from its header on: one
/// error over the parts, or over a header with no parentheses. It has no one item, so its caller
/// makes it an error node, where the block written here holds what the parts declare and the `body`
/// that uses them.
pub(crate) fn parse_for_with_parts(
    p: &mut Parser<'_>,
    start: LoopStart,
    parts_in: PartsIn,
    body: impl FnOnce(&mut Parser<'_>, HeaderEnd),
) {
    let scope = p.start();
    let header = match parts_in {
        PartsIn::WithPositions => {
            let in_parens = p.at(SyntaxKind::L_PAREN);
            parse_as_one_mistake(p, start, in_parens, |p| {
                let _ = parse_parts_and_list(p, !in_parens);
            })
        }
        PartsIn::Header => parens_with_one_mistake(p, start, |p| {
            let (parts, swallowed) = p.quietly(|p| parse_parts_and_list(p, false));
            p.report_unless_said(swallowed, parts.is_some());
            if let Some(parts) = parts {
                report_parts(p, start, parts);
            }
        }),
        PartsIn::BareHeader => {
            let from = p.checkpoint();
            let mut parts = None;
            let swallowed = p.bare_header(|p| parts = parse_parts_and_list(p, true));
            p.report_unless_said(swallowed, parts.is_some());
            if let (Some(parts), Some(header)) = (parts, p.span_since(from)) {
                report_bare_parts(p, start, parts, header);
            }
            HeaderEnd::Broken
        }
    };
    body(p, header);
    scope.complete(p, SyntaxKind::BLOCK);
}

/// Reads an item taken apart and the list after it, and gives the text of the parts, without the type
/// that may follow them. The error over them stands for the rest of the header too. The `:` of
/// Python ends a header that `is_bare`, in place of the block's `{`.
fn parse_parts_and_list(p: &mut Parser<'_>, is_bare: bool) -> Option<TextRange> {
    let from = p.checkpoint();
    if is_declaring_word(p, 0) {
        let word = p.start();
        p.bump();
        word.complete(p, SyntaxKind::ERROR);
    }
    if matches!(
        p.current(),
        SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE
    ) {
        parts::parse_parts(p, Names::Values);
    } else {
        parts::parse_part_list(p, Names::Values);
    }
    let parts = p.span_since(from);
    if parts::at_type_of_item(p) {
        let ty = p.start();
        parts::skip_type(p);
        ty.complete(p, SyntaxKind::ERROR);
    }
    if parse_list_of_pairs(p) && !(is_bare && p.at(SyntaxKind::COLON)) {
        parse_after_list(p);
    }
    parts
}

/// What's left of the header after its list, with the names that Angular's `let i = $index, first =
/// $first` declares there.
fn parse_after_list(p: &mut Parser<'_>) {
    loop {
        let rest = p.start();
        while !at_header_end(p) && !is_declaring_word(p, 0) {
            p.skip_construct();
        }
        if at_header_end(p) {
            rest.complete_unless_empty(p, SyntaxKind::ERROR);
            return;
        }
        p.bump(); // `let`
        rest.complete(p, SyntaxKind::ERROR);
        parts::parse_part_list(p, Names::Values);
    }
}

/// The list after an item taken apart, with the word before it: `of`, `in` or Go's `:= range`.
/// Returns whether one stands there.
fn parse_list_of_pairs(p: &mut Parser<'_>) -> bool {
    let word = p.start();
    if parts::at_range(p, 0) {
        p.bump(); // `:`
        p.bump(); // `=`
        p.bump(); // `range`
        word.complete(p, SyntaxKind::ERROR);
        expr::expect_expr_after(p, "of");
        return true;
    }
    let from = usize::from(p.current_range().end());
    let list = p.pieces_in(from..end_on_line(p, from));
    let is_call = is_call_for_pairs(Tokens::of(&list));
    if (p.at_contextual_kw("of") || p.at_contextual_kw("in")) && is_call {
        // Laros has no `enumerate` to look up.
        p.bump();
        skip_rest_of_header(p);
        word.complete(p, SyntaxKind::ERROR);
        return true;
    }
    word.abandon(p);
    parse_of(p, true)
}

/// Reports the `parts` that the loop's item is taken apart into.
fn report_parts(p: &mut Parser<'_>, start: LoopStart, parts: TextRange) {
    if start.is_said() {
        p.cover(parts);
        return;
    }
    let written = parts::on_one_line(&p.text()[parts]);
    let written = format!("{} ({written} of …)", start.word());
    let advice = parts::loop_instead(p, start, parts, PairOf::List);
    p.error_over(Code::S159, parts, [Arg::Text(written.into()), advice]);
}

/// Reports a `header` without parentheses, whose item is taken apart into `parts`.
fn report_bare_parts(p: &mut Parser<'_>, start: LoopStart, parts: TextRange, header: TextRange) {
    let written = format!("{} {}", start.word(), shown_header(&p.text()[header]));
    // Python and Swift go over a map's entries so too.
    let advice = parts::loop_instead(p, start, parts, PairOf::Either);
    report_header(p, start, header, written, advice);
}
