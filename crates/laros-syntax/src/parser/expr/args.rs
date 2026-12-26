//! Argument lists.

use laros_base::TextRange;
use laros_diagnostics::NoteId;

use crate::SyntaxKind;
use crate::parser::expr::atoms::at_primary_start;
use crate::parser::expr::misplaced_assign::{Named, is_swapped_unequal, parse_named_value};
use crate::parser::expr::record_map::at_header_body;
use crate::parser::expr::{operators, parse_expr};
use crate::parser::{
    CompletedMarker, ListItemEnd, Nest, Parser, decls, expected_found, is_junk, note, quoted, token,
};

/// `( arg, name: arg, … )`, an `ARG_LIST` counted as one bracket: at an opening one level
/// too deep, the error node takes the list's place.
pub(crate) fn parse_arg_list(p: &mut Parser<'_>) {
    if !p.at(SyntaxKind::L_PAREN) {
        p.error_expected(token("("));
        return;
    }
    let _ = p.nested_node(Nest::Paren, |p| {
        let m = p.start();
        parse_args(p, |_, _| {});
        m.complete(p, SyntaxKind::ARG_LIST)
    });
}

/// An attribute's arguments, `( arg, name: arg, … )`, with no node of their own, counted as
/// one bracket.
pub(crate) fn parse_arg_list_inner(p: &mut Parser<'_>) {
    if !p.at(SyntaxKind::L_PAREN) {
        p.error_expected(token("("));
        return;
    }
    let _ = p.nested(Nest::Paren, |p| parse_args(p, |_, _| {}));
}

/// An argument just read, with what its list's owner may make of it.
#[derive(Debug, Clone, Copy)]
pub(super) struct ArgRead {
    pub(super) node: CompletedMarker,
    pub(super) first_token: TextRange,
    /// The `:` after its name, for one passed by name.
    pub(super) colon: Option<TextRange>,
}

/// The `(`, the arguments and the `)`, from the `(`. Each argument is handed to `read` with the
/// cursor straight after it. Returns whether the list is closed.
pub(super) fn parse_args(
    p: &mut Parser<'_>,
    mut read: impl FnMut(&mut Parser<'_>, ArgRead),
) -> bool {
    p.bump(); // `(`
    let mut end = ListItemEnd::End;
    while !p.at(SyntaxKind::R_PAREN) && !p.at(SyntaxKind::EOF) {
        if p.take_closing_tags_for_item() {
            continue;
        }
        let item = p.checkpoint();
        let first_token = p.current_range();
        let arg = p.start();
        let mut colon = None;
        let is_named = p.at(SyntaxKind::NAME)
            && matches!(p.nth(1), SyntaxKind::COLON | SyntaxKind::EQ)
            && !is_swapped_unequal(p, 1);
        if is_named {
            let name = p.node_of(decls::parse_name_ref);
            colon = Some(p.current_range());
            parse_named_value(p, name, Named::Argument);
        } else if parse_expr(p).is_none() && !p.consumed_since(item) {
            arg.abandon(p);
            if p.at_enclosing_close_bracket() || at_header_body(p) {
                break;
            }
            skip_missing_args(p);
            continue;
        }
        let node = arg.complete(p, SyntaxKind::ARG);
        read(
            p,
            ArgRead {
                node,
                first_token,
                colon,
            },
        );
        end = p.finish_list_item(item, SyntaxKind::R_PAREN);
        if end != ListItemEnd::Next {
            break;
        }
    }
    p.close_list(end)
}

/// What stands where an argument should, up to the next token that starts one or the
/// list's close: `f(a,,b)`, `f(,)`, `f(* *)`. However many tokens and empty items it holds,
/// it's one error node with one error over it (Compiler → The front end → The parser →
/// Recovery, rule 1), and the list reads on.
fn skip_missing_args(p: &mut Parser<'_>) {
    let m = p.start();
    let junk = p.at(SyntaxKind::COMMA) || is_junk(p.current());
    loop {
        p.bump_unit();
        if p.at(SyntaxKind::R_PAREN)
            || p.at(SyntaxKind::EOF)
            || p.at_enclosing_close_bracket()
            || matches!(p.current(), SyntaxKind::L_BRACE | SyntaxKind::FAT_ARROW)
            || at_primary_start(p)
            || operators::is_prefix_op(p.current())
        {
            break;
        }
    }
    if let Some(range) = m.span(p) {
        let found = quoted(p.quote(range));
        p.error_over(expected_found(note(NoteId::AnArgument), found, junk), range);
    }
    m.complete(p, SyntaxKind::ERROR);
}
