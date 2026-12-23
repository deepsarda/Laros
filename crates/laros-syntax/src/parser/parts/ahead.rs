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
use crate::parser::parts::prop_types::DeclaredTypes;

/// What's kept of the text read ahead here, so that none is read twice.
#[derive(Debug, Default)]
pub(in crate::parser) struct BracketScans {
    /// Where the brackets read so far end, by the byte offset of each: after its close, or `None`
    /// for one that none closes.
    ends: BTreeMap<usize, Option<usize>>,
    /// The types that the file declares, for the props that have one of them.
    pub(super) types: DeclaredTypes,
}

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
        SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING | SyntaxKind::NUMBER => {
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
    let after = match after_brackets(p, open) {
        Some(after) if after.kind == SyntaxKind::COLON => after_type(p, after.end),
        after => after,
    };
    after.is_some_and(|after| after.kind == SyntaxKind::FAT_ARROW)
}

/// Where the value starts that the brackets at lookahead token `open` take apart, after the `=` of
/// `{ id } = t` or `{ id }: Todo = t`.
pub(in crate::parser) fn value_after(p: &mut Parser<'_>, open: usize) -> Option<usize> {
    let mut after = after_brackets(p, open)?;
    if after.kind == SyntaxKind::COLON {
        after = end_of_type(p, after.end)?.next;
    }
    (after.kind == SyntaxKind::EQ).then_some(after.end)
}

/// The first token that's no part of the type at byte `at`, as TypeScript writes one, for the `=>`
/// after it: that's a lambda's, and no function type's.
pub(in crate::parser) fn after_type(p: &mut Parser<'_>, at: usize) -> Option<Ahead> {
    end_of_one_type(p, at).map(|end| end.next)
}

/// Where the type at byte `at` ends, a function's with its result.
pub(in crate::parser) fn end_of_type(p: &mut Parser<'_>, mut at: usize) -> Option<PartEnd> {
    loop {
        let end = end_of_one_type(p, at)?;
        if end.next.kind != SyntaxKind::FAT_ARROW {
            return Some(end);
        }
        at = end.next.end;
    }
}

/// Where the type at byte `at` ends, or a function's parameters. What isn't quite a type may pass
/// for one: what follows it tells.
fn end_of_one_type(p: &mut Parser<'_>, mut at: usize) -> Option<PartEnd> {
    // How many `<` are open, and whether a type stands before the token, which no other follows.
    let (mut angles, mut is_whole) = (0usize, false);
    let mut last = at;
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
            _ => return Some(PartEnd { last, next: token }),
        };
        last = at;
    }
}

/// Where a part of what some brackets hold ends.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser) struct PartEnd {
    /// The end of its last token.
    pub(in crate::parser) last: usize,
    /// What follows it: a `,`, a `;`, the close of the brackets around it, or what a type can't
    /// have.
    pub(in crate::parser) next: Ahead,
}

/// Where the part ends that's read from byte `at` on.
pub(in crate::parser) fn end_of_part(p: &mut Parser<'_>, mut at: usize) -> PartEnd {
    let mut last = at;
    loop {
        let next = code_at(p, at);
        at = match next.kind {
            SyntaxKind::COMMA
            | SyntaxKind::SEMI
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::EOF => return PartEnd { last, next },
            _ => end_of_unit(p, next),
        };
        last = at;
    }
}

/// Where `token` ends, or the brackets that it opens.
pub(in crate::parser) fn end_of_unit(p: &mut Parser<'_>, token: Ahead) -> usize {
    if close_of(token.kind).is_some() {
        end_of_brackets(p, token.start).unwrap_or(p.text().len())
    } else {
        token.end
    }
}

/// The end of the field of a type that byte `at` stands in: at its `,` or its `;`, or where the
/// next line starts.
pub(super) fn end_of_field(p: &mut Parser<'_>, mut at: usize) -> usize {
    loop {
        let next = code_at(p, at);
        at = match next.kind {
            _ if next.break_before => return next.start,
            SyntaxKind::COMMA
            | SyntaxKind::SEMI
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::EOF => return next.start,
            _ => end_of_unit(p, next),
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
    if let Some(&end) = p.bracket_scans.ends.get(&open) {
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
            p.bracket_scans.ends.insert(opened, Some(token.end));
            if around.is_empty() {
                return Some(token.end);
            }
        } else if matches!(
            token.kind,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE | SyntaxKind::EOF
        ) {
            // Another bracket's close, or the end: none of those open here has its own.
            let unclosed = around.into_iter().map(|(opened, _)| (opened, None));
            p.bracket_scans.ends.extend(unclosed);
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
