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
use crate::parser::parts::type_end::arrow_after_type;
use crate::parser::tag_starts::TagStarts;
use crate::parser::{CodeFrom, Parser};

/// What's kept of the text read ahead here, so that none is read twice.
#[derive(Debug, Default)]
pub(in crate::parser) struct BracketScans {
    /// Where the brackets read so far end, by where each opens: after its close, or, for one that
    /// none closes, where the reading of it stopped.
    ends: BTreeMap<CodeFrom, Result<usize, usize>>,
    /// What [`close_nearby`] found so far, by where each bracket opens.
    closes_nearby: BTreeMap<CodeFrom, Option<Ahead>>,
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
    starts_as_one && {
        let open = p.nth_offset(0);
        // Brackets left open end with the list around them, as in `({ title ) {`.
        let (Ok(end) | Err(end)) = end_or_stop(p, open);
        matches!(
            code_at(p, end).kind,
            SyntaxKind::R_PAREN
                | SyntaxKind::COMMA
                | SyntaxKind::COLON
                | SyntaxKind::EQ
                | SyntaxKind::L_BRACE // the body, after `{ id }` and a `)` left out
        )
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

/// Whether the brackets at lookahead token `open`, after a `const`, take a value apart: `{ id } = t`,
/// `{ id }: Todo = t`, or `{ id }` with no value yet. `[a]` alone is an index, since a value may have
/// the word for its name.
pub(in crate::parser) fn at_value(p: &mut Parser<'_>, open: usize) -> bool {
    let in_braces = p.nth(open) == SyntaxKind::L_BRACE;
    opens_at(p, open)
        && after_brackets(p, open).is_some_and(|after| {
            in_braces || matches!(after.kind, SyntaxKind::COLON | SyntaxKind::EQ)
        })
}

/// Where `token` ends, or the brackets that it opens.
pub(in crate::parser) fn end_of_unit(p: &mut Parser<'_>, token: Ahead) -> usize {
    if token.kind.closing_bracket().is_some() {
        end_of_brackets(p, token.start).unwrap_or(p.text_end())
    } else {
        token.end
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

/// Asks `ask` with the text to read only to 1,000 bytes behind byte `at`, which is enough for a header, and for
/// all that one holds.
///
/// Headers are looked for at the start of any statement with parentheses, and in text too. So what's never closed
/// there, like the `<p ` of `a({ "k": "@{<p `, must not have the rest of the file read for each such line.
pub(in crate::parser) fn read_near<R>(
    p: &mut Parser<'_>,
    at: usize,
    ask: impl FnOnce(&mut Parser<'_>) -> R,
) -> R {
    let limit = p.text().floor_char_boundary(at + 1_000);
    p.with_text_to(limit, ask)
}

/// Where the element ends whose `<` is at byte `start`, if that's [near](read_near).
pub(in crate::parser) fn end_of_short_element(p: &mut Parser<'_>, start: usize) -> Option<usize> {
    read_near(p, start, |p| p.end_of_element(start))
}

/// The close of the bracket at byte `open`, if it's [near](read_near): of a header's parentheses, or of a map
/// or a lambda in `unless (f({ a: 1 })) {`. It closes all that's left open in them too. `None` behind a string
/// left open or an element with no end so near, since their text can't be told from code, and where another
/// bracket's close comes first.
pub(in crate::parser) fn close_nearby(p: &mut Parser<'_>, open: usize) -> Option<Ahead> {
    let from = p.code_from(open);
    if let Some(&close) = p.bracket_scans.closes_nearby.get(&from) {
        return close;
    }
    let close = read_near(p, open, |p| {
        let mut tags = TagStarts::after(SyntaxKind::COMMA);
        // The closes of the brackets open there, innermost last.
        let mut around = Vec::new();
        let mut at = open;
        loop {
            let token = code_at(p, at);
            if tags.starts_with(p, token) {
                at = p.end_of_element(token.start)?;
                tags.pass(SyntaxKind::SLASH_GT);
                continue;
            }
            tags.pass(CodeTokens::last_kind(token.kind));
            at = token.end;
            match token.kind {
                SyntaxKind::EOF | SyntaxKind::STRING_OPEN => return None,
                SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                    around.truncate(around.iter().rposition(|close| *close == token.kind)?);
                    if around.is_empty() {
                        return Some(token);
                    }
                }
                kind => around.extend(kind.closing_bracket()),
            }
        }
    });
    p.bracket_scans.closes_nearby.insert(from, close);
    close
}

/// [`end_of_brackets`], or, for those that never close, where the close of another bracket or the end
/// of the code stops them.
fn end_or_stop(p: &mut Parser<'_>, open: usize) -> Result<usize, usize> {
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
        if let Some(close) = token.kind.closing_bracket() {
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
