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
use crate::parser::ahead::{Ahead, CodeTokens, code_at};
use crate::parser::parts::call_type_args::Callee;
use crate::parser::parts::declaring_lines::DeclaringLines;
use crate::parser::parts::prop_types::DeclaredTypes;
use crate::parser::parts::type_end::{arrow_after_type, end_of_type};
use crate::parser::parts::word_before_list;
use crate::parser::tag_starts::TagStarts;
use crate::parser::{CodeFrom, Parser};

/// What's kept of the text read ahead here, so that none is read twice.
#[derive(Debug, Default)]
pub(in crate::parser) struct BracketScans {
    /// Where the brackets read so far end, by where each opens: after its close, or, for one that
    /// none closes, where the reading of it stopped.
    ends: BTreeMap<CodeFrom, Result<usize, usize>>,
    /// Where the [short](end_of_short_braces) braces read so far end, by where each opens.
    short_ends: BTreeMap<CodeFrom, Option<usize>>,
    /// Where the types read so far end, by where each starts.
    pub(super) type_ends: BTreeMap<CodeFrom, PartEnd>,
    /// Where the values of declarations read so far end, by where each starts.
    value_ends: BTreeMap<CodeFrom, PartEnd>,
    pub(super) declaring_lines: DeclaringLines,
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
        SyntaxKind::L_BRACE => starts_with_field(p, 0),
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

/// Whether the braces at lookahead token `open` are empty or start as a value's fields do, `{ id, …`,
/// `{ id: name`, `{ id = 1` or `{ ...rest`, which only a body of one assignment does too.
fn starts_with_field(p: &mut Parser<'_>, open: usize) -> bool {
    match p.nth(open + 1) {
        SyntaxKind::R_BRACE
        | SyntaxKind::COMMA
        | SyntaxKind::PLACEHOLDER
        | SyntaxKind::L_BRACKET => true,
        SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING | SyntaxKind::NUMBER => {
            let key = p.nth_offset(open + 1);
            let key = code_at(p, key);
            code_at(p, key.end).kind == SyntaxKind::COLON
        }
        first => {
            (first == SyntaxKind::NAME || first.is_reserved_keyword())
                && matches!(
                    p.nth(open + 2),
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
    after_brackets(p, open).is_some_and(|after| match after.kind {
        SyntaxKind::COLON => arrow_after_type(p, after.end).is_some(),
        kind => kind == SyntaxKind::FAT_ARROW,
    })
}

/// Whether a `:` follows the brackets at lookahead token `open`, the first thing in parentheses or
/// after a `,` there. No value goes on so, and a parameter taken apart has its type there.
pub(in crate::parser) fn type_follows(p: &mut Parser<'_>, open: usize) -> bool {
    opens_at(p, open)
        && after_brackets(p, open).is_some_and(|after| after.kind == SyntaxKind::COLON)
}

/// Whether the list of a loop follows the brackets at lookahead token `open`, on their line, with the
/// item's type before it or without: `{ id } of todos`, `[a, b]: Pair in pairs`.
pub(in crate::parser) fn list_follows(p: &mut Parser<'_>, open: usize) -> bool {
    after_brackets(p, open)
        .and_then(|after| word_before_list(p, after))
        .is_some_and(|word| !word.break_before)
}

/// Where the value starts that the brackets at lookahead token `open` take apart, after the `=` of
/// `{ id } = t` or `{ id }: Todo = t`.
pub(in crate::parser) fn value_after(p: &mut Parser<'_>, open: usize) -> Option<usize> {
    let mut after = after_brackets(p, open)?;
    if after.kind == SyntaxKind::COLON {
        after = end_of_type(p, after.end).next;
    }
    (after.kind == SyntaxKind::EQ).then_some(after.end)
}

/// Whether the brackets at lookahead token `open`, after a `const`, take a value apart that isn't
/// written yet: `{ id }: Todo`, or `{ id }` alone on its line. `[a]` alone is an index, since a value
/// may have the word for its name.
pub(in crate::parser) fn awaits_value(p: &mut Parser<'_>, open: usize) -> bool {
    let Some(after) = after_brackets(p, open) else {
        return false;
    };
    let ends = after.break_before
        || matches!(
            after.kind,
            SyntaxKind::SEMI | SyntaxKind::R_BRACE | SyntaxKind::EOF
        );
    after.kind == SyntaxKind::COLON
        || (ends
            && if p.nth(open) == SyntaxKind::L_BRACE {
                starts_with_field(p, open)
            } else {
                let first = p.nth_offset(open + 1);
                end_of_part(p, first).next.kind == SyntaxKind::COMMA
            })
}

/// Where a part of what some brackets hold ends.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser) struct PartEnd {
    /// The end of its last token, or where it's cut off.
    pub(in crate::parser) last: usize,
    /// What follows it: a `,`, a `;`, the close of the brackets around it, or what a type can't
    /// have.
    pub(in crate::parser) next: Ahead,
}

/// Where the part ends that's read from byte `at` on.
pub(in crate::parser) fn end_of_part(p: &mut Parser<'_>, mut at: usize) -> PartEnd {
    let mut last = at;
    let mut callee = Callee::default();
    loop {
        let next = code_at(p, at);
        at = match next.kind {
            SyntaxKind::COMMA
            | SyntaxKind::SEMI
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::EOF => return PartEnd { last, next },
            _ => match callee.end_of_type_args(p, next) {
                Some(end) => end,
                None => end_of_unit(p, next),
            },
        };
        last = at;
    }
}

/// Where the value of a declaration ends that starts with `first`: at a `,`, or with its statement.
/// One that's missing takes in the declarations after it, as in `const f = () => const g = …`, so
/// the end is kept for the value of each.
pub(in crate::parser) fn end_of_value(p: &mut Parser<'_>, first: Ahead) -> PartEnd {
    let (mut token, mut before) = (first, SyntaxKind::EQ);
    let mut tags = TagStarts::after(before);
    let mut callee = Callee::default();
    let mut last = first.start;
    let mut starts = Vec::new();
    let end = loop {
        let ends = matches!(
            token.kind,
            SyntaxKind::COMMA
                | SyntaxKind::SEMI
                | SyntaxKind::R_BRACE
                | SyntaxKind::R_PAREN
                | SyntaxKind::R_BRACKET
                | SyntaxKind::EOF
        );
        if ends || token.starts_another(before) {
            break PartEnd { last, next: token };
        }
        if before == SyntaxKind::EQ {
            let start = p.code_from(token.start);
            if let Some(&end) = p.bracket_scans.value_ends.get(&start) {
                break end;
            }
            starts.push(start);
        }
        // A `,` in an element's text ends nothing.
        let element_end = p.end_of_element_in_code(token, &tags);
        let args_end = callee.end_of_type_args(p, token);
        last = element_end
            .or(args_end)
            .unwrap_or_else(|| end_of_unit(p, token));
        tags.pass(token.kind);
        before = token.kind;
        if last != token.end {
            before = if element_end.is_some() {
                SyntaxKind::SLASH_GT
            } else {
                SyntaxKind::R_PAREN // of the brackets it opens, or of type arguments
            };
            tags.pass(before);
        }
        token = code_at(p, last);
    };
    let ends = starts.into_iter().map(|start| (start, end));
    p.bracket_scans.value_ends.extend(ends);
    end
}

/// Where `token` ends, or the brackets that it opens.
pub(in crate::parser) fn end_of_unit(p: &mut Parser<'_>, token: Ahead) -> usize {
    if close_of(token.kind).is_some() {
        end_of_brackets(p, token.start).unwrap_or(p.text_end())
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
    end_or_stop(p, open).ok()
}

/// How far the braces or the element that a header holds are read for their end, in bytes.
///
/// They're read at the start of any statement with parentheses, so what's never closed there, like the
/// `<p ` of `a({ "k": "${<p `, must not have the rest of the file read for each such line.
const LONGEST_IN_HEADER: usize = 1_000;

/// Where the element ends whose `<` is at byte `start`, if it's short enough for a header.
pub(in crate::parser) fn end_of_short_element(p: &mut Parser<'_>, start: usize) -> Option<usize> {
    let limit = p.text().floor_char_boundary(start + LONGEST_IN_HEADER);
    p.with_text_to(limit, |p| p.end_of_element(start))
}

/// Where the braces that open at byte `open` end, if they're short enough for a header: a map's or a
/// lambda's in `unless (f({ a: 1 })) {`. `None` too where an element in them has no end so near, since
/// its text can't be told from code.
pub(in crate::parser) fn end_of_short_braces(p: &mut Parser<'_>, open: usize) -> Option<usize> {
    let from = p.code_from(open);
    if let Some(&end) = p.bracket_scans.short_ends.get(&from) {
        return end;
    }
    let limit = p.text().floor_char_boundary(open + LONGEST_IN_HEADER);
    let mut code = CodeTokens::within(open, limit);
    let mut tags = TagStarts::after(SyntaxKind::COMMA);
    let mut depth = 0_usize;
    let end = loop {
        let token = code.next(p);
        if tags.starts_with(p, token) {
            if code.pass_element(p, token, &tags).is_none() {
                break None;
            }
            // Another may stand straight after it, as after a `;`.
            tags.pass(SyntaxKind::SEMI);
            continue;
        }
        tags.pass(CodeTokens::last_kind(token.kind));
        match token.kind {
            SyntaxKind::EOF => break None,
            kind if close_of(kind).is_some() => depth += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    break Some(code.at);
                }
            }
            _ => {}
        }
    };
    p.bracket_scans.short_ends.insert(from, end);
    end
}

/// [`end_of_brackets`], or, for those that never close, where the close of another bracket or the end
/// of the code stops them.
pub(super) fn end_or_stop(p: &mut Parser<'_>, open: usize) -> Result<usize, usize> {
    if let Some(&end) = p.bracket_scans.ends.get(&p.code_from(open)) {
        return end;
    }
    let mut code = CodeTokens::from(open);
    let mut tags = TagStarts::after(SyntaxKind::COMMA);
    // The brackets open there, each with its close, innermost last.
    let mut around: Vec<(usize, SyntaxKind)> = Vec::new();
    loop {
        let token = code.next(p);
        // A bracket in an element's text is no code's: `[<p>1] Go</p>]`.
        if code.pass_element(p, token, &tags).is_some() {
            // Another may stand straight after it, as after a `;`.
            tags.pass(SyntaxKind::SEMI);
            continue;
        }
        tags.pass(CodeTokens::last_kind(token.kind));
        if let Some(close) = close_of(token.kind) {
            around.push((token.start, close));
        } else if let Some((opened, _)) = around.pop_if(|(_, close)| *close == token.kind) {
            let opened = p.code_from(opened);
            p.bracket_scans.ends.insert(opened, Ok(token.end));
            if around.is_empty() {
                return Ok(token.end);
            }
        } else if matches!(
            token.kind,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE | SyntaxKind::EOF
        ) {
            // Another bracket's close, or the end: none of those open here has its own.
            for (opened, _) in around {
                let opened = p.code_from(opened);
                p.bracket_scans.ends.insert(opened, Err(token.start));
            }
            return Err(token.start);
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
