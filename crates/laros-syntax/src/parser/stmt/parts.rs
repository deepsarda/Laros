//! A value taken apart where it's declared, as JavaScript does: `{ a, b }`, `[a, b]` or
//! `(string a, number b)` in the place of one name. Laros declares each name on its own, so this
//! is one mistake, which the statement around reports.

use crate::SyntaxKind;
use crate::parser::{Nest, Parser, decls};

/// The parts at the cursor's opening bracket, through its close. Each name is written as a
/// `VALUE_DECL` of its own, so the code below that uses it still finds it.
///
/// Nothing in them is reported, since each caller always reports what they're part of: the `let`
/// before them, the `try` whose `catch` has them, or a `for`'s item, over all of them.
pub(super) fn parse_parts(p: &mut Parser<'_>) {
    let nest = match p.current() {
        SyntaxKind::L_PAREN => Nest::Paren,
        SyntaxKind::L_BRACKET => Nest::Bracket,
        _ => Nest::Map,
    };
    let from = p.checkpoint();
    let ctx = p.ctx().quiet();
    p.with_ctx(ctx, |p| {
        let _ = p.nested(nest, |p| {
            p.bump();
            parse_part_list(p);
            p.expect_close();
        });
    });
    if let Some(parts) = p.span_since(from) {
        p.cover(parts);
    }
}

/// Each part, up to the bracket that ends them, with the `,`s between.
pub(super) fn parse_part_list(p: &mut Parser<'_>) {
    loop {
        parse_part(p);
        if !p.eat(SyntaxKind::COMMA) {
            break;
        }
    }
}

/// `a`, `string a`, `a: name` or `a = 1`: the name it declares, and what stands around it.
fn parse_part(p: &mut Parser<'_>) {
    let decl = p.start();
    if p.is_type_then_value_ident() {
        decls::parse_type(p);
    } else if p.at(SyntaxKind::NAME)
        && p.nth(1) == SyntaxKind::COLON
        && p.nth(2) == SyntaxKind::NAME
    {
        let field = p.start();
        p.bump();
        p.bump(); // `:`
        field.complete(p, SyntaxKind::ERROR);
    }
    if p.at(SyntaxKind::NAME) {
        decls::parse_name_def(p);
    }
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
    rest.complete_unless_empty(p, SyntaxKind::ERROR);
    decl.complete_unless_empty(p, SyntaxKind::VALUE_DECL);
}
