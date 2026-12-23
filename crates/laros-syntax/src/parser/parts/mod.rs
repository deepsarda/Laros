//! A value taken apart where it's declared, as JavaScript does: `{ id, title }`, `[a, b]` or
//! `(string a, number b)` in the place of one name (Language specification → Declarations).
//!
//! Laros declares each name on its own, so this is one mistake, which what it stands in reports: a
//! parameter, a `const`, a loop's item, a `catch`. What they share is here:
//!
//! - [`ahead`] tells the parts from a map, a list or a type, which start as they do.
//! - [`parse_parts`] reads them. Each name in them counts as declared, so its uses are no second
//!   error.
//! - [`advice`] says what to write instead, with the names that the code has.

mod advice;
mod ahead;

use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::{Marker, Nest, Parser, decls, note};

pub(super) use self::advice::{loop_instead, on_one_line, read_each_on_its_own};
pub(super) use self::ahead::{
    BracketScans, arrow_follows, at_param, end_of_brackets, opens_at, value_after,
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
    let ctx = p.ctx().quiet();
    p.with_ctx(ctx, read);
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
    while !(matches!(
        p.current(),
        SyntaxKind::COMMA | SyntaxKind::SEMI | SyntaxKind::EOF
    ) || p.at_enclosing_close_bracket()
        || p.at_contextual_kw("of")
        || p.at_contextual_kw("in")
        || (p.in_bare_header() && (p.at(SyntaxKind::L_BRACE) || p.current_break_before())))
    {
        p.skip_construct();
    }
    names.complete(p, rest, SyntaxKind::ERROR);
}

/// The parameter taken apart [at the cursor](at_param), into the error node open around it: one
/// error over its parts, with the type and the default after them.
pub(super) fn parse_param(p: &mut Parser<'_>) {
    let from = p.checkpoint();
    let advice = if p.at(SyntaxKind::L_BRACKET) {
        NoteId::ReadItemsInTheBody
    } else {
        NoteId::ReadFieldsInTheBody
    };
    parse_parts(p, Names::Bare);
    skip_type(p);
    if p.at(SyntaxKind::EQ) {
        read_unsaid(p, |p| skip_after(p, After::Default));
    }
    if let Some(param) = p.span_since(from) {
        let written = on_one_line(&p.text()[param]);
        let args = [Arg::Text(written.into()), note(advice)];
        p.error_at(Code::S108, param, args);
    }
}

/// The type that TypeScript writes after the parts, `: Props`, if one stands at the cursor.
pub(super) fn skip_type(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::COLON) {
        read_unsaid(p, |p| skip_after(p, After::Type));
    }
}

/// What may stand after the parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum After {
    Type,
    Default,
}

/// Skips the type or the default that starts with the token at the cursor, up to what follows it.
/// A `{` is its own where it still needs one, as after the `:`, the `=` or the `&` of
/// `: Props & { id: string }`. Any other is the body, after a `)` left out.
fn skip_after(p: &mut Parser<'_>, after: After) {
    let mut goes_on = true;
    p.bump(); // `:` or `=`
    loop {
        match p.current() {
            SyntaxKind::COMMA | SyntaxKind::FAT_ARROW | SyntaxKind::EOF => return,
            SyntaxKind::EQ if after == After::Type => return,
            SyntaxKind::L_BRACE if !goes_on => return,
            _ if p.at_enclosing_close_bracket() => return,
            SyntaxKind::LT if after == After::Type => {
                p.skip_type_args();
                goes_on = false;
            }
            _ => {
                goes_on = matches!(p.current_text(), "|" | "&");
                p.skip_construct();
            }
        }
    }
}
