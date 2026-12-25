//! `after(…)`, `every(…)` and `everyFrame(…)`: a timer when a `{` follows the matching `)`, and a
//! call of a function of that name otherwise (Compiler → 10. The front end → The parser → Where
//! the grammar alone can't choose).
//!
//! **The parentheses are read before the parser knows which it is**, as a call's arguments: they
//! may hold any value, of any length, with strings and markup in it, so no lookahead finds the `)`
//! as surely as reading does. A timer then takes the one argument for its value. `everyFrame` is
//! told sooner: its parentheses hold a type and a name, which no call does.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::expr::args::{ArgRead, parse_args};
use crate::parser::expr::atoms::parse_path_expr;
use crate::parser::foreign::{Pair, Place, pair_at, parse_pair, report_no_type};
use crate::parser::{
    CompletedMarker, HeaderEnd, Nest, Parser, decls, expected_found, missing_after, note, quoted,
    stmt, token,
};

/// Whether `after(`, `every(` or `everyFrame(` stands at the cursor.
pub(super) fn at_timer_word(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
        && matches!(p.current_text(), "after" | "every" | "everyFrame")
        && p.nth(1) == SyntaxKind::L_PAREN
        && (!p.nth_break_before(1) || p.goes_on_over_lines())
}

/// The timer or the call that starts at the cursor's word.
pub(super) fn parse_timer_or_call(p: &mut Parser<'_>) -> CompletedMarker {
    let every_frame = p.current_text() == "everyFrame";
    if every_frame && at_frame_header(p) {
        return parse_every_frame(p);
    }
    let whole = p.start();
    let word = parse_path_expr(p);
    let (before, open) = (p.checkpoint(), p.current_range());
    let mut args = Vec::new();
    let mut comma = None;
    let mut list = None;
    let closed = p.nested(Nest::Header, |p| {
        let m = p.start();
        let closed = parse_args(p, |p, arg| {
            args.push(arg);
            if comma.is_none() && p.at(SyntaxKind::COMMA) {
                comma = Some((p.current_range(), p.place_of_missing()));
            }
        });
        list = Some(m.complete(p, SyntaxKind::ARG_LIST));
        closed
    });
    let header = if matches!(closed, Ok(false)) {
        if !p.in_bare_header() && !p.in_header_brackets() {
            // From here on, a `{` that a string left open took is the timer's body's again.
            let _ = p.at_swallowed_brace();
        }
        HeaderEnd::Broken
    } else {
        HeaderEnd::Closed
    };
    p.skip_extra_closes(|p, n| p.nth(n) == SyntaxKind::L_BRACE);
    // A `{` where a header around the word waits for its own `)` is that header's body.
    let has_body = p.at(SyntaxKind::L_BRACE)
        && !p.in_bare_header()
        && (header == HeaderEnd::Closed || !p.in_header_brackets());
    if !has_body {
        return whole.complete(p, SyntaxKind::CALL_EXPR);
    }

    let stray = if every_frame {
        refuse_values(p, &args)
    } else {
        take_value(p, &args, open, comma)
    };
    if let Some(Stray {
        code,
        found,
        place,
        args,
    }) = stray
        && !p.found_mistake_since(before)
    {
        p.error_said_at(code, found, place, args);
    }
    word.dissolve(p);
    if let Some(list) = list {
        list.dissolve(p);
    }
    stmt::parse_body_after(p, header, stmt::parse_block);
    whole.complete(p, SyntaxKind::TIMER_EXPR)
}

/// What a timer's parentheses hold wrong: the error to report, unless they have one.
struct Stray {
    code: Code,
    /// The token it's found at.
    found: TextRange,
    /// What's marked.
    place: TextRange,
    args: Box<[Arg]>,
}

/// Makes the one argument of an `after` or an `every` its value: there must be one, and neither a
/// name before it nor another after it, or a `,`: the first is `comma`, with where the `)` is missing
/// before it. The parentheses start at `open`.
fn take_value(
    p: &mut Parser<'_>,
    args: &[ArgRead],
    open: TextRange,
    comma: Option<(TextRange, TextRange)>,
) -> Option<Stray> {
    let Some((value, more)) = args.split_first() else {
        return Some(Stray {
            code: Code::S065,
            found: p.last_token_range()?,
            place: TextRange::empty(open.end()),
            args: missing_after("(", NoteId::MissingValue).into(),
        });
    };
    if value.colon.is_some() {
        value.node.restate(p, SyntaxKind::ERROR);
    } else {
        value.node.dissolve(p);
    }
    for arg in more {
        arg.node.restate(p, SyntaxKind::ERROR);
    }
    let behind_name = TextRange::empty(value.first_token.end());
    let colon = value.colon.map(|colon| (colon, behind_name));
    let (found, place) = colon.or(comma)?;
    let args = expected_found(token(")"), quoted(p.quote(found)), false);
    Some(Stray {
        code: Code::S020,
        found,
        place,
        args: args.into(),
    })
}

/// Refuses what stands in the parentheses of an `everyFrame`, which take a type and a name.
fn refuse_values(p: &mut Parser<'_>, args: &[ArgRead]) -> Option<Stray> {
    for arg in args {
        arg.node.restate(p, SyntaxKind::ERROR);
    }
    let found = args.first()?.first_token;
    let args = expected_found(note(NoteId::AType), quoted(p.quote(found)), false);
    Some(Stray {
        code: Code::S020,
        found,
        place: found,
        args: args.into(),
    })
}

/// Whether the parentheses after an `everyFrame` hold a type and a name. Written as in another
/// language, or with only one of the two, they have a body after them, as no call does.
fn at_frame_header(p: &mut Parser<'_>) -> bool {
    if let Some(after_type) = p.scan_type_lookahead(2)
        && p.nth(after_type) == SyntaxKind::NAME
    {
        return true;
    }
    let alone = 2 + usize::from(p.nth(2) == SyntaxKind::NAME);
    let close = pair_at(p, 2, Place::Alone)
        .and_then(Pair::end)
        .unwrap_or(alone);
    p.nth(close) == SyntaxKind::R_PAREN && p.nth(close + 1) == SyntaxKind::L_BRACE
}

/// Whether the parentheses hold a lowercase name and nothing else, which no type is.
fn at_name_alone(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
        && p.nth(1) == SyntaxKind::R_PAREN
        && !p
            .current_text()
            .starts_with(|c: char| c.is_ascii_uppercase())
}

/// `everyFrame(Duration step) { … }`. Its parameter is always a `Duration` (API reference → 12.4
/// Timers).
fn parse_every_frame(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    p.bump(); // `everyFrame`
    let header = p.paren_header(|p| {
        if let Some(pair) = pair_at(p, 0, Place::Alone)
            && !pair.is_in_order(p)
        {
            parse_pair(p, pair);
            return;
        }
        if at_name_alone(p) {
            let name = p.current_range();
            let example = format!("Duration {}", p.current_text());
            report_no_type(p, name, example);
        } else {
            let _ = decls::parse_type_of_value(p, "");
        }
        decls::parse_name_def(p);
    });
    stmt::parse_body_after(p, header, stmt::parse_block);
    m.complete(p, SyntaxKind::TIMER_EXPR)
}
