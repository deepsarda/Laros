//! `union Shape = Circle(number radius) | Square` (Language specification → Types → Unions).
//!
//! What stands between the cases another way, or in place of the `=`, is one mistake however often it
//! does: a `,`, a `:`, or braces around them all. The cases are read all the same.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::messages::S204;

use crate::SyntaxKind;
use crate::parser::decls::heritage::refuse_heritage;
use crate::parser::decls::items::parse_name_and_type_params;
use crate::parser::decls::strings::{at_string, string_left_open_at};
use crate::parser::decls::union_member::{at_case, parse_union_member};
use crate::parser::{Missing, Nest, Parser};

pub(super) fn parse_union_decl(p: &mut Parser<'_>) -> SyntaxKind {
    p.bump(); // `union`
    parse_name_and_type_params(p);
    if !p.at(SyntaxKind::COLON) {
        refuse_heritage(p, SyntaxKind::EQ);
    }
    let from = p.checkpoint();
    let mut signs = Signs::default();
    if signs.read_equals(p) {
        if p.at(SyntaxKind::L_BRACE) {
            let _ = p.nested(Nest::Block, |p| parse_members_in_braces(p, &mut signs));
        } else {
            parse_members(p, &mut signs, false);
        }
    }
    if let Some(first) = signs.first {
        if signs.lacks_one || p.found_mistake_since(from) {
            p.error_at(S204::EqualsSign {}, first);
        } else {
            p.error_with_changes(S204::EqualsSign {}, first, signs.changes);
        }
    }
    SyntaxKind::UNION_DECL
}

/// The signs that stand in a union in place of its own.
#[derive(Debug, Default)]
struct Signs {
    /// The one that has the error.
    first: Option<TextRange>,
    /// What each should be.
    changes: Vec<(TextRange, String)>,
    /// A case has no sign in front of it at all, or no case stands in the braces, so other signs alone make
    /// the union no right one.
    lacks_one: bool,
}

impl Signs {
    fn wrong(&mut self, sign: TextRange, right: &str) {
        self.first.get_or_insert(sign);
        self.changes.push((sign, right.to_owned()));
    }

    /// Reads the `=`, or what stands in its place, and returns whether the cases follow.
    fn read_equals(&mut self, p: &mut Parser<'_>) -> bool {
        if p.eat(SyntaxKind::EQ) {
            return true;
        }
        if p.at(SyntaxKind::COLON) {
            self.wrong(p.current_range(), " =");
            bump_as_error(p);
            return true;
        }
        if p.at(SyntaxKind::L_BRACE) {
            self.wrong(p.current_range(), "=");
            return true;
        }
        let ends = matches!(
            p.current(),
            SyntaxKind::SEMI | SyntaxKind::R_BRACE | SyntaxKind::EOF
        );
        let breaks_off = ends || p.current_break_before();
        if breaks_off && !p.at(SyntaxKind::PIPE) && !at_case(p, 0) {
            p.error_expected(Missing::Sign("="));
            return false;
        }
        if !p.said_at_cursor()
            && !string_left_open_at(p, 0)
            && let Some(name) = p.last_token_range()
        {
            self.wrong(TextRange::empty(name.end()), " =");
        }
        true
    }

    /// Reads the sign between two cases, or what stands in its place, and returns whether another case
    /// follows.
    fn read_next(&mut self, p: &mut Parser<'_>, in_braces: bool) -> bool {
        let sign = p.current_range();
        let is_sign = match p.current() {
            SyntaxKind::PIPE => return p.eat(SyntaxKind::PIPE),
            SyntaxKind::COMMA | SyntaxKind::PIPE_PIPE => in_braces || at_case(p, 1),
            SyntaxKind::SEMI => in_braces,
            _ => false,
        };
        if is_sign {
            let right = if p.at(SyntaxKind::PIPE_PIPE) {
                "|"
            } else {
                " |"
            };
            bump_as_error(p);
            self.wrong(sign, if p.at(SyntaxKind::R_BRACE) { "" } else { right });
            return true;
        }
        // On a line of its own, with no sign.
        let is_next = self.first.is_some() && p.current_break_before() && at_case(p, 0);
        self.lacks_one |= is_next;
        is_next
    }
}

/// Reads the cases in the braces at the cursor.
fn parse_members_in_braces(p: &mut Parser<'_>, signs: &mut Signs) {
    let open = p.current_range();
    bump_as_error(p); // `{`
    if signs.first.is_none() {
        signs.wrong(TextRange::new(open.start(), p.current_range().start()), "");
        signs.first = Some(open);
    }
    parse_members(p, signs, true);
    signs.lacks_one |= p.current_break_before();
    let end = p.last_token_range().map_or(open.end(), TextRange::end);
    let close = p.start();
    if p.at(SyntaxKind::R_BRACE) {
        signs.wrong(TextRange::new(end, p.current_range().end()), "");
    }
    p.expect_close();
    close.complete_unless_empty(p, SyntaxKind::ERROR);
}

/// Reads the cases at the cursor, up to the `}` where they stand `in_braces`.
fn parse_members(p: &mut Parser<'_>, signs: &mut Signs, in_braces: bool) {
    p.eat(SyntaxKind::PIPE);
    let mut refused = Refused::default();
    // Where the case before the last sign ends.
    let mut before = None;
    loop {
        if in_braces && matches!(p.current(), SyntaxKind::R_BRACE | SyntaxKind::EOF) {
            signs.lacks_one |= before.is_none();
            break;
        }
        let from = p.checkpoint();
        if at_null(p) {
            refused.null(p, before);
        } else if at_value(p) {
            refused.value(p);
        } else {
            let is_nullable = parse_union_member(p);
            if is_nullable && !p.found_mistake_since(from) {
                refused.question(p);
            }
            if in_braces {
                signs.lacks_one |= skip_to_next(p);
            }
        }
        before = p.last_token_range().map(TextRange::end);
        // Where neither a case nor a sign was read, there's none to go on to.
        if !signs.read_next(p, in_braces) || !p.consumed_since(from) {
            break;
        }
    }
    refused.report_nulls(p);
}

/// Skips what a case in braces has besides its name and its fields, like the value that an `enum` gives
/// it, and returns whether there was any.
fn skip_to_next(p: &mut Parser<'_>) -> bool {
    let from = p.checkpoint();
    let err = p.start();
    while !(matches!(
        p.current(),
        SyntaxKind::PIPE
            | SyntaxKind::PIPE_PIPE
            | SyntaxKind::COMMA
            | SyntaxKind::SEMI
            | SyntaxKind::R_BRACE
            | SyntaxKind::EOF
    ) || p.current_break_before()
        || p.at_enclosing_close_bracket())
    {
        p.skip_construct();
    }
    err.complete_unless_empty(p, SyntaxKind::ERROR);
    p.consumed_since(from)
}

/// What stands among the cases and is none. Each kind has one error, at the first.
#[derive(Debug, Default)]
struct Refused {
    /// The first `null`, or `?` behind a case.
    null: Option<TextRange>,
    /// What takes each of them out.
    out: Vec<(TextRange, String)>,
    has_value: bool,
}

impl Refused {
    /// Reads the `null` at the cursor. Its quick fix also takes out the `|` that it has in front, or
    /// behind it where it's the first. `before` is where the case before it ends.
    fn null(&mut self, p: &mut Parser<'_>, before: Option<TextSize>) {
        let null = p.current_range();
        let sign = p.last_token_range().filter(|_| before.is_some());
        bump_as_error(p);
        let (found, out) = if let (Some(before), Some(sign)) = (before, sign) {
            let start = self
                .out
                .last()
                .map_or(before, |last| before.max(last.0.end()));
            (sign.cover(null), TextRange::new(start, null.end()))
        } else if p.at(SyntaxKind::PIPE) {
            let next = p.nth_range(1).start();
            (
                null.cover(p.current_range()),
                TextRange::new(null.start(), next),
            )
        } else {
            (null, null)
        };
        self.take_out(found, out);
    }

    /// The `?` behind a case, just read.
    fn question(&mut self, p: &Parser<'_>) {
        if let Some(question) = p.last_token_range() {
            self.take_out(question, question);
        }
    }

    fn take_out(&mut self, found: TextRange, out: TextRange) {
        self.null.get_or_insert(found);
        self.out.push((out, String::new()));
    }

    fn report_nulls(self, p: &mut Parser<'_>) {
        if let Some(found) = self.null {
            let message = S204::Nullable {
                found: p.quote(found),
            };
            p.error_with_changes(message, found, self.out);
        }
    }

    /// Reads the text, the number or the like at the cursor.
    fn value(&mut self, p: &mut Parser<'_>) {
        let from = p.checkpoint();
        let err = p.start();
        p.skip_construct();
        err.complete(p, SyntaxKind::ERROR);
        if let Some(value) = p.span_since(from)
            && !std::mem::replace(&mut self.has_value, true)
        {
            p.error_at(S204::Values {}, value);
        }
    }
}

/// Whether `null` stands at the cursor, where a case goes, or JavaScript's `undefined`.
fn at_null(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::KW_NULL) || p.at_contextual_kw("undefined")
}

/// Whether a value stands at the cursor, where a case goes. `3D` is a name that starts with a digit.
fn at_value(p: &mut Parser<'_>) -> bool {
    match p.current() {
        SyntaxKind::MULTILINE_STRING_OPEN | SyntaxKind::KW_TRUE | SyntaxKind::KW_FALSE => true,
        SyntaxKind::NUMBER => !p.current_text().contains(|c: char| c.is_ascii_alphabetic()),
        _ => at_string(p, 0) && !string_left_open_at(p, 0),
    }
}

fn bump_as_error(p: &mut Parser<'_>) {
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}
