//! What tells a value taken apart from a map, a list or a type, read ahead of the cursor.
//!
//! `{ id }` and `[a, b]` start a value and a type of TypeScript's as well, and with default values
//! in them they hold any code. So **what follows the brackets tells**, and no reading of what's in
//! them: the `=` of `const { id } = t`, the `=>` after a lambda's list, and in a list of parameters
//! no name, which a type has after it.
//!
//! It writes no events, and reads no text twice, however the brackets nest: a reading keeps where
//! each bracket in it closes.

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, CodeTokens, code_at};

/// Where the brackets read ahead so far end, by the byte offset of each: after its close, or
/// `None` for one that none closes.
#[derive(Debug, Default)]
pub(in crate::parser) struct BracketScans(BTreeMap<usize, Option<usize>>);

/// Whether a `{` or a `[` stands at lookahead token `n`.
pub(in crate::parser) fn opens_at(p: &mut Parser<'_>, n: usize) -> bool {
    matches!(p.nth(n), SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET)
}

/// Whether what stands at the cursor, where a parameter goes, takes it apart. A type written as in
/// TypeScript, `{ id: string } user`, has a name after it. And the braces after a `)` left out are
/// a body, unless they start as fields do.
pub(in crate::parser) fn at_param(p: &mut Parser<'_>) -> bool {
    let starts_as_one = match p.current() {
        SyntaxKind::L_BRACKET => true,
        SyntaxKind::L_BRACE => starts_with_field(p),
        _ => false,
    };
    starts_as_one
        && match after_brackets(p, 0) {
            Some(after) => matches!(
                after.kind,
                SyntaxKind::R_PAREN
                    | SyntaxKind::COMMA
                    | SyntaxKind::COLON
                    | SyntaxKind::EQ
                    | SyntaxKind::L_BRACE // the body, after `{ id }` and a `)` left out
            ),
            None => list_closes_instead(p),
        }
}

/// Whether the brackets at the cursor, which nothing closes, end with the list around them on their
/// line, as in `({ title ) {`.
fn list_closes_instead(p: &mut Parser<'_>) -> bool {
    let mut at = p.nth_offset(1);
    loop {
        let token = code_at(p, at);
        if token.break_before {
            return false;
        }
        at = match token.kind {
            SyntaxKind::R_PAREN => return true,
            SyntaxKind::R_BRACE | SyntaxKind::R_BRACKET | SyntaxKind::EOF => return false,
            kind if close_of(kind).is_some() => match end_of_brackets(p, token.start) {
                Some(end) => end,
                None => return false,
            },
            _ => token.end,
        };
    }
}

/// Whether the braces at the cursor are empty or start as a value's fields do, `{ id, …`,
/// `{ id: name`, `{ id = 1` or `{ ...rest`, which only a body of one assignment does too.
fn starts_with_field(p: &mut Parser<'_>) -> bool {
    match p.nth(1) {
        SyntaxKind::R_BRACE
        | SyntaxKind::COMMA
        | SyntaxKind::PLACEHOLDER
        | SyntaxKind::L_BRACKET => true,
        SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING => {
            let key = p.nth_offset(1);
            let key = code_at(p, key);
            code_at(p, key.end).kind == SyntaxKind::COLON
        }
        first => {
            (first == SyntaxKind::NAME || first.is_reserved_keyword())
                && matches!(
                    p.nth(2),
                    SyntaxKind::R_BRACE
                        | SyntaxKind::R_PAREN // its own close is left out
                        | SyntaxKind::COMMA
                        | SyntaxKind::COLON
                        | SyntaxKind::EQ
                )
        }
    }
}

/// Whether a `=>` follows the list that opens at lookahead token `open`, with the type that
/// TypeScript writes before it or without: then it's a lambda's, whatever it holds.
pub(in crate::parser) fn arrow_follows(p: &mut Parser<'_>, open: usize) -> bool {
    follows(p, open, SyntaxKind::FAT_ARROW).is_some()
}

/// Where the value starts that the brackets at lookahead token `open` take apart, after the `=` of
/// `{ id } = t` or `{ id }: Todo = t`.
pub(in crate::parser) fn value_after(p: &mut Parser<'_>, open: usize) -> Option<usize> {
    follows(p, open, SyntaxKind::EQ)
}

/// Where the token of `kind` ends that stands after the brackets at lookahead token `open`, with a
/// `: Type` before it or without.
fn follows(p: &mut Parser<'_>, open: usize, kind: SyntaxKind) -> Option<usize> {
    let mut after = after_brackets(p, open)?;
    if after.kind == SyntaxKind::COLON {
        after = after_type(p, after.end)?;
    }
    (after.kind == kind).then_some(after.end)
}

/// The first token that's no part of the type at byte `at`, as TypeScript writes one. It's for the
/// `=` or the `=>` after it, so what isn't quite a type may pass for one.
fn after_type(p: &mut Parser<'_>, mut at: usize) -> Option<Ahead> {
    // How many `<` are open, and whether a type stands before the token, which no other follows.
    let (mut angles, mut is_whole) = (0usize, false);
    loop {
        let token = code_at(p, at);
        at = token.end;
        is_whole = match token.kind {
            SyntaxKind::DOT | SyntaxKind::PIPE => false,
            _ if &p.text()[token.start..token.end] == "&" => false,
            SyntaxKind::COMMA if angles > 0 => false,
            SyntaxKind::LT => {
                angles += 1;
                false
            }
            SyntaxKind::GT => {
                angles = angles.checked_sub(1)?;
                true
            }
            SyntaxKind::QUESTION => true,
            SyntaxKind::L_BRACKET => {
                at = end_of_brackets(p, token.start)?;
                true
            }
            SyntaxKind::L_BRACE | SyntaxKind::L_PAREN if !is_whole => {
                at = end_of_brackets(p, token.start)?;
                true
            }
            SyntaxKind::NAME | SyntaxKind::NUMBER | SyntaxKind::STRING_CLOSE if !is_whole => true,
            kind if kind.is_reserved_keyword() && !is_whole => true,
            _ => return Some(token),
        };
    }
}

/// The first token after the brackets that open at lookahead token `open`, if they close.
fn after_brackets(p: &mut Parser<'_>, open: usize) -> Option<Ahead> {
    let open = p.nth_offset(open);
    end_of_brackets(p, open).map(|end| code_at(p, end))
}

/// Where the brackets that open at byte `open` end, if they close: before the end of the line in a
/// hole that ends with it.
pub(in crate::parser) fn end_of_brackets(p: &mut Parser<'_>, open: usize) -> Option<usize> {
    if let Some(&end) = p.bracket_scans.0.get(&open) {
        return end;
    }
    let mut code = if p.in_one_line_hole() {
        CodeTokens::within(open, p.end_of_line())
    } else {
        CodeTokens::from(open)
    };
    // The brackets open there, each with its close, innermost last.
    let mut around: Vec<(usize, SyntaxKind)> = Vec::new();
    loop {
        let token = code.next(p);
        if let Some(close) = close_of(token.kind) {
            around.push((token.start, close));
        } else if let Some((opened, _)) = around.pop_if(|(_, close)| *close == token.kind) {
            p.bracket_scans.0.insert(opened, Some(token.end));
            if around.is_empty() {
                return Some(token.end);
            }
        } else if matches!(
            token.kind,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE | SyntaxKind::EOF
        ) {
            // Another bracket's close, or the end: none of those open here has its own.
            let unclosed = around.into_iter().map(|(opened, _)| (opened, None));
            p.bracket_scans.0.extend(unclosed);
            return None;
        }
    }
}

/// The close of the bracket that a token of `kind` opens, if it opens one.
const fn close_of(kind: SyntaxKind) -> Option<SyntaxKind> {
    match kind {
        SyntaxKind::L_PAREN => Some(SyntaxKind::R_PAREN),
        SyntaxKind::L_BRACKET => Some(SyntaxKind::R_BRACKET),
        SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE | SyntaxKind::DOLLAR_L_BRACE => {
            Some(SyntaxKind::R_BRACE)
        }
        _ => None,
    }
}
