//! `config`, `env`, `tokens`, and `theme` block parsers.

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::decls::{parse_attribute, parse_name_def, parse_name_ref, parse_type};
use crate::parser::{BracketKind, Parser, expr};

pub(crate) fn parse_config_entries(p: &mut Parser<'_>, end_tok: SyntaxKind) {
    laros_base::maybe_grow(|| {
        while !p.at(end_tok) && !p.at(SyntaxKind::EOF) {
            if p.eat(SyntaxKind::SEMI) || p.eat(SyntaxKind::COMMA) {
                continue;
            }
            if p.at_contextual_kw("env") && p.nth(1) == SyntaxKind::L_BRACE {
                let em = p.start();
                p.bump(); // `env`
                p.bump(); // `{`
                p.nesting_depth += 1;
                p.bracket_stack.push(BracketKind::BlockBrace);
                while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
                    if p.eat(SyntaxKind::SEMI) {
                        continue;
                    }
                    let before = p.offset();
                    let dm = p.start();
                    while p.at(SyntaxKind::AT) {
                        parse_attribute(p);
                    }
                    p.eat_contextual_kw("public");
                    parse_type(p);
                    parse_name_def(p);
                    if p.eat(SyntaxKind::EQ) {
                        expr::parse_expr(p);
                    }
                    dm.complete(p, SyntaxKind::ENV_DECL);
                    p.eat(SyntaxKind::SEMI);
                    p.ensure_progress(
                        before,
                        "unexpected token in `env` block",
                        "Write an environment declaration like `string dbUrl`.",
                    );
                }
                p.bracket_stack.pop();
                p.nesting_depth -= 1;
                p.expect(SyntaxKind::R_BRACE, "`}`");
                em.complete(p, SyntaxKind::ENV_BLOCK);
                continue;
            }

            let entry = p.start();
            if p.at(SyntaxKind::STRING_OPEN) || p.at(SyntaxKind::BAD_STRING) {
                expr::parse_string_expr(p);
            } else if p.at(SyntaxKind::NAME) || p.current().is_reserved_keyword() {
                parse_name_ref(p);
            } else {
                p.error_bump(
                    "expected config setting name",
                    "Write `setting: value` or `section { ... }`.",
                );
                entry.abandon(p);
                continue;
            }

            if p.eat(SyntaxKind::COLON) {
                expr::parse_expr(p);
            } else if p.at(SyntaxKind::L_BRACE) {
                if !p.check_and_skip_excess_nesting(SyntaxKind::L_BRACE, SyntaxKind::R_BRACE) {
                    p.bump();
                    p.nesting_depth += 1;
                    p.bracket_stack.push(BracketKind::BlockBrace);
                    parse_config_entries(p, SyntaxKind::R_BRACE);
                    p.bracket_stack.pop();
                    p.nesting_depth -= 1;
                    p.expect(SyntaxKind::R_BRACE, "`}`");
                }
            } else {
                p.error_here(
                    Code::S020,
                    [
                        Arg::Text("expected `:` or `{` after config entry name".into()),
                        Arg::Text("Write `name: value` or `name { ... }`.".into()),
                    ],
                );
            }
            entry.complete(p, SyntaxKind::CONFIG_ENTRY);
            p.eat(SyntaxKind::COMMA);
            p.eat(SyntaxKind::SEMI);
        }
    });
}

pub(super) fn parse_tokens_or_theme_body(p: &mut Parser<'_>, has_name: bool) {
    p.bump(); // `tokens` or `theme`
    if has_name {
        parse_name_def(p);
    }
    if !p.expect(SyntaxKind::L_BRACE, "`{`") {
        return;
    }
    p.bracket_stack.push(BracketKind::BlockBrace);
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if p.eat(SyntaxKind::SEMI) {
            continue;
        }
        let group_before = p.offset();
        let group = p.start();
        parse_name_def(p);
        if p.expect(SyntaxKind::L_BRACE, "`{`") {
            p.bracket_stack.push(BracketKind::BlockBrace);
            while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
                if p.eat(SyntaxKind::SEMI) || p.eat(SyntaxKind::COMMA) {
                    continue;
                }
                let entry_before = p.offset();
                let entry = p.start();
                parse_name_def(p);
                if p.expect(SyntaxKind::COLON, "`:`") {
                    if p.at(SyntaxKind::STRING_OPEN) || p.at(SyntaxKind::BAD_STRING) {
                        expr::parse_string_expr(p);
                    } else {
                        // Switch to DesignToken mode for `4px`, `1.5rem`, `#fff`, etc.
                        p.switch_mode(Mode::DesignToken);
                        if p.at(SyntaxKind::DESIGN_TOKEN_VALUE) {
                            p.bump();
                        } else {
                            p.error_here(
                                Code::S020,
                                [
                                    Arg::Text("expected design token value after `:`".into()),
                                    Arg::Text("Write a CSS value or quoted string.".into()),
                                ],
                            );
                        }
                        p.switch_mode(Mode::Code);
                    }
                }
                entry.complete(p, SyntaxKind::TOKEN_ENTRY);
                p.eat(SyntaxKind::COMMA);
                p.eat(SyntaxKind::SEMI);
                p.ensure_progress(
                    entry_before,
                    "unexpected token in design token group",
                    "Write a token entry like `sm: 4px`.",
                );
            }
            p.bracket_stack.pop();
            p.expect(SyntaxKind::R_BRACE, "`}`");
        }
        group.complete(p, SyntaxKind::TOKEN_GROUP);
        p.ensure_progress(
            group_before,
            "unexpected token in `tokens` / `theme` block",
            "Write a token group like `space { sm: 4px }`.",
        );
    }
    p.bracket_stack.pop();
    p.expect(SyntaxKind::R_BRACE, "`}`");
}
