//! `config`: its settings, and the variables of its `env` block (Language specification →
//! Declarations → Other declarations).

use laros_diagnostics::NoteId;

use crate::SyntaxKind;
use crate::parser::decls::body::Body;
use crate::parser::decls::header::{Header, Lacks};
use crate::parser::decls::lists::{Lines, parse_fields};
use crate::parser::decls::strings::{at_string, skip_string_left_open};
use crate::parser::decls::typed_name::parse_typed_name;
use crate::parser::decls::{parse_attributes, parse_name_ref};
use crate::parser::{Checkpoint, Nest, Parser, either, expr, note, stmt};

pub(super) fn parse_config_decl(p: &mut Parser<'_>) -> SyntaxKind {
    Header::start(p).body(p, Body::Config, Lacks::Brace);
    SyntaxKind::CONFIG_DECL
}

/// Settings, up to `close`, which it leaves.
pub(crate) fn parse_config_entries(p: &mut Parser<'_>, close: SyntaxKind) {
    parse_fields(p, close, NoteId::AConfigEntry, parse_config_entry);
}

/// One setting, `name: value` or `name { … }`, or the `env` block.
fn parse_config_entry(p: &mut Parser<'_>) {
    if p.at_contextual_kw("env") && p.nth(1) != SyntaxKind::COLON {
        let env = p.start();
        Header::start(p).body(p, Body::Env, Lacks::Brace);
        env.complete(p, SyntaxKind::ENV_BLOCK);
        return;
    }

    let entry = p.start();
    let key = p.start();
    if at_string(p, 0) {
        expr::parse_string_expr(p);
    } else if p.at(SyntaxKind::NAME) {
        parse_name_ref(p);
    } else {
        p.error_expected(note(NoteId::AConfigSetting));
        key.abandon(p);
        entry.abandon(p);
        return;
    }
    key.complete(p, SyntaxKind::CONFIG_KEY);

    if p.eat(SyntaxKind::COLON) {
        expr::expect_expr_after(p, ":");
        entry.complete(p, SyntaxKind::CONFIG_ENTRY);
        stmt::refuse_minus_below(p, Parser::skip_rest_of_field_item);
        return;
    }
    if p.at(SyntaxKind::L_BRACE) {
        let _ = p.nested(Nest::Block, |p| {
            p.bump(); // `{`
            parse_config_entries(p, SyntaxKind::R_BRACE);
            p.expect_close();
        });
    } else if !skip_string_left_open(p) {
        p.error_expected_here(either(":", "{"));
    }
    entry.complete(p, SyntaxKind::CONFIG_ENTRY);
}

/// The variables of an `env` block, one per line, up to its `}`, which it leaves.
pub(super) fn parse_env_vars(p: &mut Parser<'_>) {
    let mut lines = Lines::of(NoteId::AnEnvDeclaration);
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if lines.between_items(p, NoteId::AnotherDeclaration) {
            continue;
        }
        let from = p.checkpoint();
        let item = lines.start(p);
        let var = p.start();
        parse_attributes(p);
        if p.at_contextual_kw("public") && p.nth(1) != SyntaxKind::EQ {
            p.bump_remap(Some(SyntaxKind::PUBLIC_KW));
        }
        parse_typed_name(p, false);
        let has_value = p.eat(SyntaxKind::EQ);
        if has_value {
            expr::expect_expr_after(p, "=");
        }
        var.complete_unless_empty(p, SyntaxKind::ENV_DECL);
        if has_value {
            stmt::refuse_minus_below(p, Parser::skip_rest_of_line);
        }
        skip_rest_of_broken_line(p, from);
        lines.finish(p, item, NoteId::AnotherDeclaration);
        if p.at_enclosing_close_bracket() {
            break;
        }
    }
}

/// Skips what's left of the line whose item, begun at `from`, found a mistake, as one error node:
/// the item's error is the one for the line. An item that took no token is that text itself.
pub(super) fn skip_rest_of_broken_line(p: &mut Parser<'_>, from: Checkpoint) {
    if !p.found_mistake_since(from) {
        return;
    }
    let err = p.start();
    if !p.consumed_since(from) && !p.at_enclosing_close_bracket() {
        p.skip_construct();
    }
    p.skip_rest_of_line();
    err.complete_unless_empty(p, SyntaxKind::ERROR);
}
