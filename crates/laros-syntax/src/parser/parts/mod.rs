//! A value taken apart where it's declared, as JavaScript does: `{ id, title }`, `[a, b]` or
//! `(string a, number b)` in the place of one name (Language specification → Declarations).
//!
//! Laros declares each name on its own, so this is one mistake, which what it stands in reports: a
//! parameter, a `const`, a loop's item, a `catch`. What they share is here:
//!
//! - [`ahead`] tells the parts from a map, a list or a type, which start as they do, and
//!   [`type_end`] where the type after them ends.
//! - [`parse_parts`] reads them. Each name in them counts as declared, so its uses are no second
//!   error.
//! - [`advice`] and [`loop_advice`] say what to write instead, with the names that the code has, and
//!   [`props`] writes a component's as the parameters they are, with what [`prop_types`] finds of
//!   their types.
//!
//! [`value_type`] reads what a value shows of its type, for each message that writes one: a prop's
//! default has it, and so does any other value whose declaration says none.

mod advice;
mod ahead;
mod call_type_args;
mod declaring_lines;
mod loop_advice;
mod prop_types;
mod props;
mod type_end;
mod value_type;

use laros_diagnostics::{Arg, NoteId, messages::S108};

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::at_colon_eq;
use crate::parser::parts::type_end::end_of_type_without_value;
use crate::parser::{Marker, Nest, Parser, decls, note};

pub(super) use self::advice::{on_one_line, read_each_on_its_own};
pub(super) use self::ahead::{
    BracketScans, PartEnd, arrow_follows, at_param, awaits_value, end_of_brackets, end_of_part,
    end_of_short_braces, end_of_short_element, end_of_unit, end_of_value, list_follows, opens_at,
    type_follows, value_after,
};
pub(super) use self::loop_advice::loop_instead;
pub(super) use self::prop_types::{
    PropTypes, is_type_of_file, type_of_field, type_with_any_left_out,
};
pub(super) use self::props::{
    DefaultValue, Params, Prop, default_in, params_for_props, props_at, types_after, value_to_write,
};
pub(super) use self::type_end::{after_type, arrow_after_type, end_of_type};
pub(super) use self::value_type::{
    MARKUP, SharedType, TypeToWrite, ValueType, type_shown_by, type_shown_with, type_to_write,
    type_to_write_for,
};

/// What each name in the parts is in the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Names {
    /// A `VALUE_DECL` of its own, where statements stand: the code below finds a value.
    Values,
    /// A `NAME_DEF` straight in the error node around, where no statement can stand.
    Bare,
}

impl Names {
    /// Ends `node`, which holds a part or some of one: only a declaration is made of nodes.
    fn complete(self, p: &mut Parser<'_>, node: Marker, kind: SyntaxKind) {
        match self {
            Self::Values => {
                node.complete_unless_empty(p, kind);
            }
            Self::Bare => node.abandon(p),
        }
    }
}

/// The parts at the cursor's opening bracket, through its close.
///
/// Nothing in them is reported, since each caller always reports what they're part of: the `const`
/// before them, the parameter they stand for, the `try` whose `catch` has them, or a `for`'s item.
pub(super) fn parse_parts(p: &mut Parser<'_>, names: Names) {
    read_unsaid(p, |p| parse_brackets(p, names));
}

/// Reads with `read` what's part of a mistake that the caller reports.
fn read_unsaid(p: &mut Parser<'_>, read: impl FnOnce(&mut Parser<'_>)) {
    let from = p.checkpoint();
    read(p);
    if let Some(range) = p.span_since(from) {
        p.cover(range);
    }
}

fn parse_brackets(p: &mut Parser<'_>, names: Names) {
    let nest = match p.current() {
        SyntaxKind::L_PAREN => Nest::Paren,
        SyntaxKind::L_BRACKET => Nest::Bracket,
        _ => Nest::Map,
    };
    let _ = p.nested(nest, |p| {
        p.bump();
        parse_part_list(p, names);
        p.expect_close();
    });
}

/// Each part, up to the bracket that ends them, with the `,`s between.
pub(super) fn parse_part_list(p: &mut Parser<'_>, names: Names) {
    loop {
        parse_part(p, names);
        if !p.eat(SyntaxKind::COMMA) {
            break;
        }
    }
}

/// `a`, `string a`, `a: name`, `...rest` or `a = 1`: the name it declares, and what stands around
/// it. The names of parts in it, as in `user: { name }`, stand beside the others.
fn parse_part(p: &mut Parser<'_>, names: Names) {
    let part = p.start();
    if p.is_type_then_value_ident() {
        decls::parse_type(p);
    } else {
        let before = p.start();
        p.eat(SyntaxKind::PLACEHOLDER); // `...rest`
        skip_key(p);
        names.complete(p, before, SyntaxKind::ERROR);
    }
    if opens_at(p, 0) {
        part.abandon(p);
        parse_brackets(p, names);
        skip_rest_of_part(p, names);
        return;
    }
    if p.at(SyntaxKind::NAME) {
        decls::parse_name_def(p);
    }
    skip_rest_of_part(p, names);
    names.complete(p, part, SyntaxKind::VALUE_DECL);
}

/// `title:` before the name that's declared for that field, in braces. In `{ title: string }`,
/// which gives it a type, `title` is the name.
fn skip_key(p: &mut Parser<'_>) {
    if p.innermost_bracket() != Some(Nest::Map) {
        return;
    }
    match p.current() {
        SyntaxKind::STRING_OPEN
        | SyntaxKind::BAD_STRING
        | SyntaxKind::NUMBER
        | SyntaxKind::L_BRACKET => {
            p.skip_construct();
            p.eat(SyntaxKind::COLON);
        }
        key if (key == SyntaxKind::NAME || key.is_reserved_keyword())
            && p.nth(1) == SyntaxKind::COLON
            && (p.nth(2) == SyntaxKind::NAME || opens_at(p, 2)) =>
        {
            p.bump();
            p.bump(); // `:`
        }
        _ => {}
    }
}

/// What follows a part's name, like its default value.
fn skip_rest_of_part(p: &mut Parser<'_>, names: Names) {
    let rest = p.start();
    if !at_range(p, 0) {
        skip_type(p);
    }
    while !(matches!(
        p.current(),
        SyntaxKind::COMMA | SyntaxKind::SEMI | SyntaxKind::EOF
    ) || p.at_enclosing_close_bracket()
        || p.at_contextual_kw("of")
        || p.at_contextual_kw("in")
        || at_range(p, 0)
        || (p.in_bare_header() && (p.at(SyntaxKind::L_BRACE) || p.current_break_before())))
    {
        p.skip_construct();
    }
    names.complete(p, rest, SyntaxKind::ERROR);
}

/// Whether Go's `:= range` stands at lookahead token `n`, after the names of a loop.
pub(super) fn at_range(p: &mut Parser<'_>, n: usize) -> bool {
    at_colon_eq(p, n) && p.nth_is_contextual_kw(n + 2, "range")
}

/// The parameter taken apart [at the cursor](at_param), into the error node open around it: one
/// error over its parts, with the type and the default after them. `instead` says what to write,
/// where it's not one parameter whose fields or items the body reads.
pub(super) fn parse_param(p: &mut Parser<'_>, instead: Option<Arg>) {
    let from = p.checkpoint();
    let advice = instead.unwrap_or_else(|| {
        note(if p.at(SyntaxKind::L_BRACKET) {
            NoteId::ReadItemsInTheBody
        } else {
            NoteId::ReadFieldsInTheBody
        })
    });
    parse_parts(p, Names::Bare);
    skip_type(p);
    if p.at(SyntaxKind::EQ) {
        read_unsaid(p, skip_default);
    }
    if let Some(param) = p.span_since(from) {
        let written = on_one_line(&p.text()[param]);
        let message = S108 {
            found: written,
            fix: advice,
        };
        p.error_at(message, param);
    }
}

/// Whether the `:` at the cursor stands before the type of a loop's item, and its list after that,
/// as in `{ id }: Todo of todos`. Before the list alone, as Java has it, it's the word for `of`.
pub(super) fn at_type_of_item(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::COLON) && {
        let at = p.nth_offset(0);
        let colon = code_at(p, at);
        word_before_list(p, colon).is_some()
    }
}

/// The `of` or the `in` before the list of a loop, when `after`, what stands after the item, is that
/// word or the `:` before the item's type and then the word.
pub(super) fn word_before_list(p: &mut Parser<'_>, after: Ahead) -> Option<Ahead> {
    let word = if after.kind == SyntaxKind::COLON {
        end_of_type(p, after.end).next
    } else {
        after
    };
    is_word_before_list(p, word).then_some(word)
}

/// Whether `token` is the `of` or the `in` before the list of a loop.
fn is_word_before_list(p: &Parser<'_>, token: Ahead) -> bool {
    matches!(&p.text()[token.start..token.end], "of" | "in")
}

/// The type that TypeScript writes after the parts, `: Props`, if one stands at the cursor. A `>`
/// too many after it is part of it.
pub(super) fn skip_type(p: &mut Parser<'_>) {
    skip_type_through(p, |p, at| end_of_type(p, at).last);
}

/// [`skip_type`] in a declaration that has no value yet.
pub(super) fn skip_type_without_value(p: &mut Parser<'_>) {
    skip_type_through(p, end_of_type_without_value);
}

/// Skips the `:` at the cursor, if one is there, and the type after it, which starts at a byte and
/// ends where `end_of` says.
fn skip_type_through(p: &mut Parser<'_>, end_of: impl FnOnce(&mut Parser<'_>, usize) -> usize) {
    if !p.at(SyntaxKind::COLON) {
        return;
    }
    let at = p.current_range().end().into();
    let end = end_of(p, at);
    read_unsaid(p, |p| {
        p.bump(); // `:`
        skip_type_up_to(p, end);
        while p.at(SyntaxKind::GT) {
            p.bump();
        }
    });
}

/// Skips what stands up to byte `end`, where the type at the cursor [ends](end_of_type), token by
/// token: a `<` in it opens no tag, wherever it stands, and a bracket that's never closed takes
/// nothing past that end. It's part of a mistake that the caller reports, so nothing in it is
/// another.
pub(super) fn skip_type_up_to(p: &mut Parser<'_>, end: usize) {
    let from = p.checkpoint();
    let as_written = std::mem::replace(&mut p.reads_closes_as_written, true);
    while p.nth_offset(0) < end && !p.at(SyntaxKind::EOF) {
        if matches!(
            p.current(),
            SyntaxKind::STRING_OPEN | SyntaxKind::MULTILINE_STRING_OPEN
        ) {
            p.skip_construct();
        } else {
            p.bump();
        }
    }
    p.reads_closes_as_written = as_written;
    if let Some(ty) = p.span_since(from) {
        p.cover(ty);
    }
}

/// Skips the default at the cursor's `=`, up to what follows it. A `{` is its own straight after
/// the `=`. Any other is the body, after a `)` left out.
fn skip_default(p: &mut Parser<'_>) {
    p.bump(); // `=`
    let mut is_empty = true;
    while !matches!(
        p.current(),
        SyntaxKind::COMMA | SyntaxKind::FAT_ARROW | SyntaxKind::EOF
    ) && !p.at_enclosing_close_bracket()
        && (is_empty || !p.at(SyntaxKind::L_BRACE))
    {
        p.skip_construct();
        is_empty = false;
    }
}
