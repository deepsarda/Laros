//! `tokens` and `theme`: groups of design tokens, and what a token's value is (Language
//! specification → Declarations → Other declarations; `DesignToken = identifier ":" ( string_lit |
//! css_number )`).

use laros_base::{TextRange, is_invisible_char};
use laros_diagnostics::{
    NoteId,
    messages::{S119, S190},
};

use crate::SyntaxKind;
use crate::lexer::{Mode, is_in_name, range_usize};
use crate::parser::decls::body::Body;
use crate::parser::decls::config::skip_rest_of_broken_line;
use crate::parser::decls::dispatch;
use crate::parser::decls::header::{Header, Lacks};
use crate::parser::decls::items::parse_name_alone;
use crate::parser::decls::lists::{Lines, parse_fields};
use crate::parser::decls::names::{cant_be_a_name, parse_name_of_entry};
use crate::parser::{Missing, Parser, expr};

/// `tokens { … }`, or `theme name { … }`.
pub(super) fn parse_tokens_decl(p: &mut Parser<'_>, kind: SyntaxKind) -> SyntaxKind {
    let header = Header::start(p);
    if kind == SyntaxKind::THEME_DECL {
        parse_name_alone(p, "A theme");
    }
    header.body(p, Body::TokenGroups, Lacks::Brace);
    kind
}

/// The groups, one per line, up to the `}`, which it leaves.
pub(super) fn parse_groups(p: &mut Parser<'_>) {
    let mut lines = Lines::default();
    // Whether a token that's in no group has the error for them all.
    let mut said_outside = false;
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if lines.between_items(p) {
            continue;
        }
        let from = p.checkpoint();
        let item = lines.start(p);
        if p.at(SyntaxKind::NAME)
            && p.nth(1) == SyntaxKind::COLON
            && p.nth(2) != SyntaxKind::L_BRACE
        {
            if !std::mem::replace(&mut said_outside, true) {
                p.error_here(S190::Group {});
            }
            parse_entry(p);
        } else if p.at(SyntaxKind::NAME) {
            let group = p.start();
            let name = p.start();
            let header = Header::start(p);
            name.complete(p, SyntaxKind::NAME_DEF);
            header.body(p, Body::TokenEntries, Lacks::Brace);
            group.complete(p, SyntaxKind::TOKEN_GROUP);
        } else {
            parse_name_of_entry(p); // no name: its error
            skip_rest_of_broken_line(p, from);
        }
        lines.finish(p, item);
        if p.at_enclosing_close_bracket() {
            break;
        }
    }
}

/// One group's entries, up to the `}`, which it leaves.
pub(super) fn parse_entries(p: &mut Parser<'_>) {
    parse_fields(p, SyntaxKind::R_BRACE, parse_entry);
}

/// `brand: "#0a7"`. A group in its place, `gray { light: "#fafafa" }`, has one error at its name.
fn parse_entry(p: &mut Parser<'_>) {
    let entry = p.start();
    let (from, name) = (p.checkpoint(), p.current_range());
    parse_name_of_entry(p);
    let has_colon = p.eat(SyntaxKind::COLON);
    if p.consumed_since(from) && p.at(SyntaxKind::L_BRACE) {
        Body::TokenEntries.in_braces(p);
        p.repeat_errors_since(from);
        p.error_at(S190::GroupInAGroup {}, name);
        entry.complete(p, SyntaxKind::ERROR);
        return;
    }
    if has_colon {
        parse_value(p);
    } else {
        p.error_expected(Missing::Colon);
    }
    entry.complete_unless_empty(p, SyntaxKind::TOKEN_ENTRY);
}

/// A token's value, after its `:`.
fn parse_value(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::STRING_OPEN) || p.at(SyntaxKind::BAD_STRING) {
        expr::parse_string_expr(p);
        return;
    }
    if p.at(SyntaxKind::MULTILINE_STRING_OPEN) {
        refuse_multiline_string(p);
        return;
    }
    if p.eat_placeholder_item() {
        return;
    }
    if p.refused_placeholder_at(0) {
        p.refuse_placeholder();
        return;
    }
    if let Some(value) = value_below(p) {
        p.bump_trivia_before(value); // the other mode ends at a line break
    }
    // Any other value is one token to the entry's end, so what no number is still reads whole.
    p.switch_mode(Mode::DesignToken);
    let value = p.at(SyntaxKind::DESIGN_TOKEN_VALUE).then(|| {
        let range = p.current_range();
        let behind = p.rest_in_reach(p.blanks_end(range.end().into()));
        let value = entry_value(p.current_text(), behind.starts_with(':'));
        (range, value)
    });
    if let Some((range, value)) = value
        && !value.is_empty()
    {
        let range = range_usize(
            usize::from(range.start()),
            usize::from(range.start()) + value.len(),
        );
        p.bump_prefix(SyntaxKind::DESIGN_TOKEN_VALUE, value.len());
        p.switch_mode(Mode::Code);
        if !is_css_number(value) {
            refuse_value(p, range, value);
        }
        return;
    }
    p.switch_mode(Mode::Code);
    p.error_expected(Missing::After(NoteId::MissingValue));
}

/// Where a token's value starts, if one stands on a line below its `:`, and not what follows an
/// entry without one: another entry, another group, or a declaration.
fn value_below(p: &mut Parser<'_>) -> Option<usize> {
    // What no code has starts a value too: the `#` of a color. A character that isn't seen is only
    // before one.
    let (first, is_refused) = p.first_after_blanks();
    let start = usize::from(first.start());
    let is_below = p.text()[p.offset()..start].contains('\n');
    if is_refused && is_below && !p.text()[start..].starts_with(is_invisible_char) {
        return Some(start);
    }
    let ends_entry = matches!(
        p.current(),
        SyntaxKind::COMMA | SyntaxKind::SEMI | SyntaxKind::R_BRACE | SyntaxKind::EOF
    );
    let starts_another = (p.at(SyntaxKind::NAME) || cant_be_a_name(p, 0))
        && matches!(p.nth(1), SyntaxKind::COLON | SyntaxKind::L_BRACE);
    let is_value = p.current_break_before()
        && !ends_entry
        && !starts_another
        && !dispatch::at_top_level_recovery(p)
        && !dispatch::at_declaration_for_type(p);
    is_value.then(|| p.current_token_start())
}

/// A `"""` string, which a token doesn't take: one error node and one error.
fn refuse_multiline_string(p: &mut Parser<'_>) {
    let from = p.checkpoint();
    let err = p.start();
    p.skip_construct();
    err.complete(p, SyntaxKind::ERROR);
    if let Some(range) = p.span_since(from) {
        p.error_at(S119 {}, range);
    }
}

/// The entry's value in `text`, which runs to the `;`, the `}`, the comment or the line's end after it, and
/// `has_colon` if a `:` is what follows: up to a `,` with the next entry behind it, or nothing, or to where
/// another entry starts with nothing between them, as in `4px b: 8px`. Any other `,` is the value's, as in
/// `Inter, sans-serif`. After a `(` that's never closed, the first `;` or `}` ends it.
fn entry_value(text: &str, has_colon: bool) -> &str {
    let mut depth = 0usize;
    let mut open = 0;
    let mut word = 0;
    for (at, byte) in text.bytes().enumerate() {
        match byte {
            b'(' => {
                if depth == 0 {
                    open = at;
                }
                depth += 1;
            }
            b')' => depth = depth.saturating_sub(1),
            b',' if depth == 0 && ends_entry(&text[at + 1..], has_colon) => {
                return text[..at].trim_end();
            }
            b' ' | b'\t' => word = at + 1,
            b':' if depth == 0 && word > 0 && is_name(&text[word..at]) => {
                return text[..word].trim_end();
            }
            _ => {}
        }
    }
    let end = if depth == 0 {
        None
    } else {
        text[open..].find([';', '}'])
    };
    end.map_or(text, |end| text[..open + end].trim_end())
}

/// Whether a `,` ends its entry, with `rest` behind it, and then a `:` if it `has_colon`.
fn ends_entry(rest: &str, has_colon: bool) -> bool {
    let rest = rest.trim_start();
    let name = rest.split(':').next().unwrap_or_default().trim_end();
    rest.is_empty() || ((has_colon || name.len() < rest.len()) && is_name(name))
}

/// Whether `word` is meant as a token's name, one that starts with a digit too.
fn is_name(word: &str) -> bool {
    !word.is_empty() && word.chars().all(is_in_name)
}

/// Refuses the `value` at `range`, which is no number. The quick fix writes quotes around it, unless it's a
/// number with a space in front of its unit: `"4 px"` is no size.
fn refuse_value(p: &mut Parser<'_>, range: TextRange, value: &str) {
    if is_css_number(&value.replace([' ', '\t'], "")) {
        p.error_at(S119 {}, range);
    } else {
        let text = value.replace('\\', "\\\\").replace('"', "\\\"");
        p.error_with_unsafe_fix(S119 {}, range, range, format!("\"{text}\""));
    }
}

/// Whether `value` is a decimal number, as code writes one, with or without the CSS unit that touches it:
/// letters, or `%`.
fn is_css_number(value: &str) -> bool {
    let Some(after) = after_digits(value) else {
        return false;
    };
    let has_leading_zero = value.starts_with('0') && value.len() - after.len() > 1;
    let after = match after.strip_prefix('.').map(after_digits) {
        Some(None) => return false,
        Some(Some(after)) => after,
        None => after,
    };
    let exponent = after.strip_prefix(['e', 'E']);
    let unit = exponent
        .and_then(|digits| after_digits(digits.strip_prefix(['+', '-']).unwrap_or(digits)))
        .unwrap_or(after);
    !has_leading_zero && (unit == "%" || unit.bytes().all(|b| b.is_ascii_alphabetic()))
}

/// What follows the digits that `text` starts with, which may have a `_` between two of them.
fn after_digits(text: &str) -> Option<&str> {
    let is_digit = |b: &u8| b.is_ascii_digit() || *b == b'_';
    let (digits, rest) = text.split_at(text.bytes().take_while(is_digit).count());
    digits
        .split('_')
        .all(|part| !part.is_empty())
        .then_some(rest)
}
