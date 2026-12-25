//! A name where it's declared or used, and what's written in its place that is none.

use laros_base::TextRange;
use laros_diagnostics::{
    NoteId,
    messages::{S095, S106, S107},
};

use crate::SyntaxKind;
use crate::name_case::{in_lower_camel_case, lowercase_fix};
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::{Parser, note};

/// A name being declared: `NAME_DEF`. Without one, one error at the token and no node.
pub(crate) fn parse_name_def(p: &mut Parser<'_>) {
    parse_name(p, SyntaxKind::NAME_DEF);
}

/// [`parse_name_def`], returning where the name is.
pub(super) fn parse_new_name(p: &mut Parser<'_>) -> Option<TextRange> {
    let name = p.at(SyntaxKind::NAME).then(|| p.current_range());
    parse_name_def(p);
    name
}

/// A name being used: `NAME_REF`. Without one, one error at the token and no node.
pub(crate) fn parse_name_ref(p: &mut Parser<'_>) {
    parse_name(p, SyntaxKind::NAME_REF);
}

/// A name as a `kind` node. A missing name is an error at the token where it should
/// stand, with no node: a zero-width node would hold nothing, and the list or statement
/// around takes the token into an error node of its own. A keyword on the name's line is
/// the name its writer meant: one error at it, in an error node, and what follows reads
/// as it would after a name. So are a `_` and a number where a name is declared. A string left
/// open is read there, with its own error.
fn parse_name(p: &mut Parser<'_>, kind: SyntaxKind) {
    if p.at(SyntaxKind::NAME) {
        let m = p.start();
        p.bump();
        m.complete(p, kind);
    } else if p.at_keyword_as_name() {
        bump_keyword_as_name(p);
    } else if kind == SyntaxKind::NAME_DEF
        && let Some(why) = why_no_name(p, 0)
        && !p.current_break_before()
        && !p.said_at_cursor()
    {
        let range = p.current_range();
        let written = p.quote(range);
        p.cover(range); // the lexer's own error for `1a`
        p.error_bump(S107 {
            found: written,
            why,
        });
    } else if !skip_string_left_open(p) {
        p.error_expected(note(NoteId::AName));
    }
}

/// Why lookahead token `n`, written where a name goes, can't be one: a `_` alone, or a number,
/// `1a` included. `None` for any other token.
pub(super) fn why_no_name(p: &mut Parser<'_>, n: usize) -> Option<NoteId> {
    if p.nth(n) == SyntaxKind::UNDERSCORE {
        return Some(NoteId::TheWildcard);
    }
    let digit_first = p
        .nth_text(n)
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_digit);
    (digit_first && p.nth(n) != SyntaxKind::EOF).then_some(NoteId::StartsWithADigit)
}

/// A keyword of the language written where a name goes, at the current token: one error at
/// it, `S095`, in an error node.
pub(crate) fn bump_keyword_as_name(p: &mut Parser<'_>) {
    let range = p.current_range();
    let keyword = p.quote(range);
    p.error_bump(S095 { name: keyword });
}

/// Reports a constant declared with the name in `range`, which starts with an uppercase letter, and
/// returns the name to give it, for a message beside this one to write the same. One with a letter
/// that no name has is the lexer's to report.
pub(crate) fn report_uppercase_constant(p: &mut Parser<'_>, range: TextRange) -> String {
    let name = &p.text()[range];
    if name.is_ascii() {
        let fix = lowercase_fix(p.quote(range), name);
        p.error_at(
            S106 {
                kind: NoteId::ConstantNames,
                fix,
            },
            range,
        );
    }
    in_lower_camel_case(name)
}
