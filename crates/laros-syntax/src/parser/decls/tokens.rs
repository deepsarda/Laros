//! `tokens` and `theme`: groups of design tokens, and what a token's value is (Language
//! specification → Declarations → Other declarations; `DesignToken = identifier ":" ( string_lit |
//! css_number )`).

use laros_base::{TextRange, is_invisible_char};
use laros_diagnostics::{
    Message, NoteId,
    messages::{S011, S012, S054, S119},
};

use crate::SyntaxKind;
use crate::lexer::{Mode, range_usize};
use crate::parser::decls::body::Body;
use crate::parser::decls::config::skip_rest_of_broken_line;
use crate::parser::decls::header::{Header, Lacks};
use crate::parser::decls::items::parse_name_alone;
use crate::parser::decls::lists::{Lines, parse_fields};
use crate::parser::decls::{css_number, dispatch, parse_name_def};
use crate::parser::lines::first_line_of;
use crate::parser::{Parser, expr, note};

/// `tokens { … }`, or `theme name { … }`.
pub(super) fn parse_tokens_decl(p: &mut Parser<'_>, kind: SyntaxKind) -> SyntaxKind {
    let header = Header::start(p);
    if kind == SyntaxKind::THEME_DECL {
        parse_name_alone(p, NoteId::ATheme);
    }
    header.body(p, Body::TokenGroups, Lacks::Brace);
    kind
}

/// The groups, one per line, up to the `}`, which it leaves.
pub(super) fn parse_groups(p: &mut Parser<'_>) {
    let mut lines = Lines::of(NoteId::ATokenGroup);
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if lines.between_items(p, NoteId::AnotherGroup) {
            continue;
        }
        let from = p.checkpoint();
        let item = lines.start(p);
        if p.at(SyntaxKind::NAME) {
            let group = p.start();
            let name = p.start();
            let header = Header::start(p);
            name.complete(p, SyntaxKind::NAME_DEF);
            header.body(p, Body::TokenEntries, Lacks::Brace);
            group.complete(p, SyntaxKind::TOKEN_GROUP);
        } else {
            parse_name_def(p); // no name: its error
            skip_rest_of_broken_line(p, from);
        }
        lines.finish(p, item, NoteId::AnotherGroup);
        if p.at_enclosing_close_bracket() {
            break;
        }
    }
}

/// One group's entries, up to the `}`, which it leaves.
pub(super) fn parse_entries(p: &mut Parser<'_>) {
    parse_fields(p, SyntaxKind::R_BRACE, NoteId::ATokenEntry, |p| {
        let entry = p.start();
        parse_name_def(p);
        if p.expect(SyntaxKind::COLON, ":") {
            parse_value(p);
        }
        entry.complete_unless_empty(p, SyntaxKind::TOKEN_ENTRY);
    });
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
    let value = p
        .at(SyntaxKind::DESIGN_TOKEN_VALUE)
        .then(|| (p.current_range(), entry_value(p.current_text())));
    if let Some((range, value)) = value
        && !value.is_empty()
    {
        let range = range_usize(
            usize::from(range.start()),
            usize::from(range.start()) + value.len(),
        );
        p.bump_prefix(SyntaxKind::DESIGN_TOKEN_VALUE, value.len());
        p.switch_mode(Mode::Code);
        report_value(p, range, value);
        return;
    }
    p.switch_mode(Mode::Code);
    p.error_expected(note(NoteId::ADesignTokenValue));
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
    let starts_another =
        p.at(SyntaxKind::NAME) && matches!(p.nth(1), SyntaxKind::COLON | SyntaxKind::L_BRACE);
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
        let words: Vec<&str> = p.text()[range]
            .trim_matches('"')
            .split_whitespace()
            .collect();
        let on_one_line = css_number::as_string(&words.join(" "));
        let opener = p.quote(first_line_of(p.text(), range));
        p.error_at(
            S119 {
                found: opener,
                right: on_one_line,
            },
            range,
        );
    }
}

/// The entry's value in `text`, which runs to the `;`, the `}` or the line's end after it: up to a
/// `,` outside parentheses, which ends the entry too, or to where another entry starts with
/// nothing between them, as in `4px b: 8px`. After a `(` that's never closed, the first `;` or
/// `}` does.
fn entry_value(text: &str) -> &str {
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
            b',' if depth == 0 => return text[..at].trim_end(),
            b' ' | b'\t' => word = at + 1,
            b':' if depth == 0 && word > 0 && is_name(&text.as_bytes()[word..at]) => {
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

/// Whether `word` is a name, as a token's is.
fn is_name(word: &[u8]) -> bool {
    word.first().is_some_and(u8::is_ascii_alphabetic)
        && word.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_')
}

/// Reports the value at `range` when it's no number a token takes. A number written wrong in the
/// way one can be in code too gets the same error there.
fn report_value(p: &mut Parser<'_>, range: TextRange, value: &str) {
    let Err(wrong) = css_number::check(value) else {
        return;
    };
    let found = p.quote(range);
    let message: Message = match wrong {
        css_number::Wrong::Underscore(right) => S011 { found, right }.into(),
        css_number::Wrong::NoDigitBeforePoint(right) => S012 { found, right }.into(),
        css_number::Wrong::NoDigitAfterPoint(right) => S054 { found, right }.into(),
        css_number::Wrong::NoValue(right) => S119 { found, right }.into(),
    };
    p.error_at(message, range);
}
