//! A name where it's declared or used, and what's written in its place that is none.

use laros_base::TextRange;
use laros_diagnostics::messages::{S013, S095};

use crate::SyntaxKind;
use crate::name_case::{in_lower_camel_case, in_upper_camel_case};
use crate::parser::decls::dispatch::is_declaration_word;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::{Missing, Parser};

/// A name being declared: `NAME_DEF`. Without one, one error at the token and no node.
pub(crate) fn parse_name_def(p: &mut Parser<'_>) {
    parse_name(p, SyntaxKind::NAME_DEF, Missing::Name);
}

/// [`parse_name_def`] for the name of what's called `what`, like a parameter, after its type.
pub(crate) fn parse_name_of(p: &mut Parser<'_>, what: &str) {
    parse_name(p, SyntaxKind::NAME_DEF, Missing::NameOf(what));
}

/// [`parse_name_def`], returning where the name is.
pub(super) fn parse_new_name(p: &mut Parser<'_>) -> Option<TextRange> {
    let name = p.at(SyntaxKind::NAME).then(|| p.current_range());
    parse_name_def(p);
    name
}

/// A name being used: `NAME_REF`. Without one, one error at the token and no node.
pub(crate) fn parse_name_ref(p: &mut Parser<'_>) {
    parse_name(p, SyntaxKind::NAME_REF, Missing::Name);
}

/// A name as a `kind` node. A missing name is an error at the token where it should
/// stand, with no node: a zero-width node would hold nothing, and the list or statement
/// around takes the token into an error node of its own. A keyword on the name's line is
/// the name its writer meant: one error at it, in an error node, and what follows reads
/// as it would after a name. So are a `_` and a number where a name is declared, and what a `-`
/// joins to one. A string left open is read there, with its own error. Without any of them, the name is
/// `missing`.
///
/// In a file of the standard library, a declared name may be a keyword: code only writes it behind a dot, as
/// in `format.number(n)`, where every word is a name.
fn parse_name(p: &mut Parser<'_>, kind: SyntaxKind, missing: Missing<'_>) {
    let may_be_a_keyword = kind == SyntaxKind::NAME_DEF && p.file().in_library().is_some();
    if p.at(SyntaxKind::NAME) || may_be_a_keyword && p.current().is_reserved_keyword() {
        let (name, is_type) = (p.current_range(), after_word_for_type(p));
        let m = p.start();
        p.bump_remap(Some(SyntaxKind::NAME));
        m.complete(p, kind);
        if kind == SyntaxKind::NAME_DEF {
            refuse_dashes(p, name, is_type);
        }
    } else if (p.current_break_before() || !refuse_as_name(p, kind)) && !skip_string_left_open(p) {
        p.error_expected(missing);
    }
}

/// [`parse_name_def`] for the name that starts an entry of a block. What can't be a name is meant as one on
/// a line of its own too.
pub(super) fn parse_name_of_entry(p: &mut Parser<'_>) {
    if !refuse_as_name(p, SyntaxKind::NAME_DEF) {
        parse_name_def(p);
    }
}

/// Takes a keyword that's written as the name of a `kind` node, or a `_` or a number where one is declared,
/// with its error. Returns whether one of them was there.
fn refuse_as_name(p: &mut Parser<'_>, kind: SyntaxKind) -> bool {
    if p.current().is_reserved_keyword() {
        bump_keyword_as_name(p);
        return true;
    }
    let is_refused = kind == SyntaxKind::NAME_DEF && cant_be_a_name(p, 0) && !p.said_at_cursor();
    if is_refused && p.at(SyntaxKind::UNDERSCORE) {
        p.error_bump(S013::Underscore {});
    } else if is_refused {
        let range = p.current_range();
        let found = p.quote(range);
        let example = if after_word_for_type(p) {
            "Item2"
        } else {
            "item2"
        };
        p.cover(range); // the lexer's own error for `1a`
        p.error_bump(S013::StartsWithADigit { found, example });
    }
    is_refused
}

/// Whether lookahead token `n`, written where a name goes, is meant as one and can't be: a `_`
/// alone, or a number, `1a` included.
pub(super) fn cant_be_a_name(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::UNDERSCORE || p.nth_text(n).starts_with(|c: char| c.is_ascii_digit())
}

/// Whether the word before the cursor declares something whose name starts with a capital letter, as
/// `record` does, or the sign before it a case of a union.
fn after_word_for_type(p: &Parser<'_>) -> bool {
    p.last_token_range().is_some_and(|before| {
        let before = &p.text()[before];
        is_declaration_word(before) || matches!(before, "=" | "|")
    })
}

/// Takes what a `-` joins to the `name` that was just read, as in `first-name`: one error over all of it,
/// whose quick fix writes the words together. Each of them counts as declared, so that a `first-name`
/// further down has no error of its own.
fn refuse_dashes(p: &mut Parser<'_>, name: TextRange, is_type: bool) {
    // The text behind the name says it, whatever mode goes on there.
    let at_dash = |p: &Parser<'_>| {
        let behind = p.text()[p.offset()..].strip_prefix('-');
        behind.is_some_and(|word| word.starts_with(|c: char| c.is_ascii_alphanumeric()))
    };
    if !at_dash(p) {
        return;
    }
    let mut range = name;
    let err = p.start();
    while at_dash(p) {
        p.bump(); // `-`
        range = range.cover(p.current_range());
        if p.at(SyntaxKind::NAME) {
            let word = p.start();
            p.bump();
            word.complete(p, SyntaxKind::NAME_DEF);
        } else {
            p.bump();
        }
    }
    err.complete(p, SyntaxKind::ERROR);
    let right = in_upper_camel_case(&p.text()[range]).unwrap_or_default();
    let right = if is_type {
        right
    } else {
        in_lower_camel_case(&right)
    };
    p.cover(range);
    p.error_with_fix(S013::Dash { right: &right }, range, right.clone());
}

/// A keyword of the language written where a name goes, at the current token: one error at
/// it, `S095`, in an error node.
pub(crate) fn bump_keyword_as_name(p: &mut Parser<'_>) {
    let range = p.current_range();
    let keyword = p.quote(range);
    p.error_bump(S095 { name: keyword });
}
