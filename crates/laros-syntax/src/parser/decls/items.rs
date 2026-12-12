//! Declaration bodies, attributes, type parameters, parameter lists, and clauses.

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::parser::decls::{parse_name_def, parse_name_ref, parse_return_type, parse_type};
use crate::parser::{BracketKind, Parser, expr, stmt};

pub(crate) fn parse_attribute(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `@`
    if p.at(SyntaxKind::NAME) || p.current().is_reserved_keyword() {
        parse_name_ref(p);
    } else {
        p.error_here(
            Code::S020,
            [
                Arg::Text("expected attribute name after `@`".into()),
                Arg::Text("Write an attribute name such as `@public` or `@fresh(10m)`.".into()),
            ],
        );
    }
    if p.at(SyntaxKind::L_PAREN) && !p.current_break_before() {
        let args = p.start();
        expr::parse_arg_list_inner(p);
        args.complete(p, SyntaxKind::ATTR_ARG_LIST);
    }
    m.complete(p, SyntaxKind::ATTRIBUTE);
}

pub(crate) fn parse_function_decl_body(p: &mut Parser<'_>) {
    p.bump(); // `function`
    parse_return_type(p);
    parse_name_def(p);
    if p.at(SyntaxKind::LT) {
        parse_type_param_list(p);
    }
    parse_param_list(p);
    parse_clauses(p);
    if p.at(SyntaxKind::L_BRACE) {
        stmt::parse_block(p);
    }
}

pub(super) fn parse_ui_decl_body(p: &mut Parser<'_>, allow_type_params: bool) {
    p.bump(); // `component` | `page` | `layout`
    parse_name_def(p);
    if allow_type_params && p.at(SyntaxKind::LT) {
        parse_type_param_list(p);
    }
    parse_param_list(p);
    parse_clauses(p);
    stmt::parse_ui_body(p);
}

pub(super) fn parse_store_decl_body(p: &mut Parser<'_>) {
    p.bump(); // `store`
    parse_name_def(p);
    stmt::parse_block(p);
}

pub(super) fn parse_record_decl_body(p: &mut Parser<'_>) {
    p.bump(); // `record`
    parse_name_def(p);
    if p.at(SyntaxKind::LT) {
        parse_type_param_list(p);
    }
    parse_field_block(p);
}

fn parse_field_block(p: &mut Parser<'_>) {
    if !p.expect(SyntaxKind::L_BRACE, "`{`") {
        return;
    }
    p.bracket_stack.push(BracketKind::BlockBrace);
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if p.eat(SyntaxKind::SEMI) || p.eat(SyntaxKind::COMMA) {
            continue;
        }
        let before = p.offset();
        let field = p.start();
        while p.at(SyntaxKind::AT) {
            parse_attribute(p);
        }
        parse_type(p);
        parse_name_def(p);
        if p.eat(SyntaxKind::EQ) {
            expr::parse_expr(p);
        }
        field.complete(p, SyntaxKind::FIELD_DECL);
        p.eat(SyntaxKind::SEMI);
        p.eat(SyntaxKind::COMMA);
        p.ensure_progress(
            before,
            "unexpected token in field list",
            "Write a field declaration like `string name`.",
        );
    }
    p.bracket_stack.pop();
    p.expect(SyntaxKind::R_BRACE, "`}`");
}

pub(super) fn parse_union_decl_body(p: &mut Parser<'_>) {
    p.bump(); // `union`
    parse_name_def(p);
    if p.at(SyntaxKind::LT) {
        parse_type_param_list(p);
    }
    p.expect(SyntaxKind::EQ, "`=`");
    p.eat(SyntaxKind::PIPE);
    parse_union_member(p);
    while p.eat(SyntaxKind::PIPE) {
        parse_union_member(p);
    }
}

fn parse_union_member(p: &mut Parser<'_>) {
    let m = p.start();
    while p.at(SyntaxKind::AT) {
        parse_attribute(p);
    }
    if p.eat_contextual_kw("type")
        || matches!(
            p.current(),
            SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
        )
    {
        parse_type(p);
    } else if p.at(SyntaxKind::NAME) {
        // Either a dotted/generic type (`pkg.Type`, `List<T>`) or a case (`Circle(number r)`).
        if p.nth(1) == SyntaxKind::DOT || p.nth(1) == SyntaxKind::LT {
            parse_type(p);
        } else {
            parse_name_def(p);
            if p.at(SyntaxKind::L_PAREN) && !p.current_break_before() {
                parse_param_list(p);
            }
        }
    } else {
        p.error_here(
            Code::S020,
            [
                Arg::Text("expected union member".into()),
                Arg::Text("Write a case name like `Circle(number r)` or `type User`.".into()),
            ],
        );
    }
    m.complete(p, SyntaxKind::UNION_MEMBER);
}

pub(super) fn parse_newtype_decl_body(p: &mut Parser<'_>) {
    p.bump(); // `newtype`
    parse_name_def(p);
    if p.expect(SyntaxKind::L_PAREN, "`(`") {
        p.bracket_stack.push(BracketKind::Paren);
        parse_type(p);
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_PAREN, "`)`");
    }
}

pub(super) fn parse_interface_decl_body(p: &mut Parser<'_>) {
    p.bump(); // `interface`
    parse_name_def(p);
    if !p.expect(SyntaxKind::L_BRACE, "`{`") {
        return;
    }
    p.bracket_stack.push(BracketKind::BlockBrace);
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if p.eat(SyntaxKind::SEMI) {
            continue;
        }
        let fm = p.start();
        while p.at(SyntaxKind::AT) {
            parse_attribute(p);
        }
        if p.at(SyntaxKind::KW_FUNCTION) {
            parse_function_decl_body(p);
            fm.complete(p, SyntaxKind::FUNCTION_DECL);
        } else {
            p.error_bump(
                "expected function signature in interface",
                "Write `function ReturnType name(...)`.",
            );
            fm.abandon(p);
        }
    }
    p.bracket_stack.pop();
    p.expect(SyntaxKind::R_BRACE, "`}`");
}

pub(super) fn parse_impl_decl_body(p: &mut Parser<'_>) {
    p.bump(); // `impl`
    parse_type(p);
    if p.eat(SyntaxKind::KW_FOR) {
        parse_type(p);
    }
    if !p.expect(SyntaxKind::L_BRACE, "`{`") {
        return;
    }
    p.bracket_stack.push(BracketKind::BlockBrace);
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if p.eat(SyntaxKind::SEMI) {
            continue;
        }
        let fm = p.start();
        while p.at(SyntaxKind::AT) {
            parse_attribute(p);
        }
        if p.at(SyntaxKind::KW_FUNCTION) {
            parse_function_decl_body(p);
            fm.complete(p, SyntaxKind::FUNCTION_DECL);
        } else {
            p.error_bump(
                "expected function in `impl` block",
                "Write `function ...` inside `impl`.",
            );
            fm.abandon(p);
        }
    }
    p.bracket_stack.pop();
    p.expect(SyntaxKind::R_BRACE, "`}`");
}

pub(super) fn parse_collection_decl_body(p: &mut Parser<'_>) {
    p.bump(); // `collection`
    parse_name_def(p);
    p.eat_contextual_kw("from");
    if p.at(SyntaxKind::STRING_OPEN) || p.at(SyntaxKind::BAD_STRING) {
        expr::parse_string_expr(p);
    }
    parse_field_block(p);
}

pub(super) fn parse_tag_decl_body(p: &mut Parser<'_>) {
    p.bump(); // `tag`
    parse_name_def(p);
    if p.at(SyntaxKind::L_PAREN) && !p.current_break_before() {
        parse_param_list(p);
    }
}

fn parse_type_param_list(p: &mut Parser<'_>) {
    if p.check_and_skip_excess_nesting(SyntaxKind::LT, SyntaxKind::GT) {
        return;
    }
    let m = p.start();
    p.bump(); // `<`
    p.nesting_depth += 1;
    while !p.at(SyntaxKind::GT) && !p.at(SyntaxKind::EOF) {
        let tp = p.start();
        parse_name_def(p);
        tp.complete(p, SyntaxKind::TYPE_PARAM);
        if !p.eat(SyntaxKind::COMMA) {
            break;
        }
    }
    p.nesting_depth -= 1;
    p.expect(SyntaxKind::GT, "`>`");
    m.complete(p, SyntaxKind::TYPE_PARAM_LIST);
}

pub(crate) fn parse_param_list(p: &mut Parser<'_>) {
    if p.check_and_skip_excess_nesting(SyntaxKind::L_PAREN, SyntaxKind::R_PAREN) {
        return;
    }
    let m = p.start();
    if !p.expect(SyntaxKind::L_PAREN, "`(`") {
        m.abandon(p);
        return;
    }
    p.nesting_depth += 1;
    p.bracket_stack.push(BracketKind::Paren);

    while !p.at(SyntaxKind::R_PAREN) && !p.at(SyntaxKind::EOF) {
        if p.at(SyntaxKind::L_BRACE) || p.at(SyntaxKind::FAT_ARROW) {
            break;
        }
        let pm = p.start();
        while p.at(SyntaxKind::AT) {
            parse_attribute(p);
        }
        parse_return_type(p);
        parse_name_def(p);
        if p.at(SyntaxKind::L_PAREN) {
            // SignatureParam: `void mark(boolean done)`
            parse_param_list(p);
        } else if p.eat(SyntaxKind::EQ) {
            expr::parse_expr(p);
        }
        pm.complete(p, SyntaxKind::PARAM);

        if !p.eat(SyntaxKind::COMMA) {
            break;
        }
    }

    p.bracket_stack.pop();
    p.nesting_depth -= 1;
    p.expect(SyntaxKind::R_PAREN, "`)`");
    m.complete(p, SyntaxKind::PARAM_LIST);
}

fn parse_clauses(p: &mut Parser<'_>) {
    while p.at(SyntaxKind::NAME)
        && matches!(p.current_text(), "requires" | "uses" | "reports" | "where")
    {
        let m = p.start();
        let kw = p.current_text();
        p.bump();
        if kw == "where" {
            loop {
                parse_name_ref(p);
                p.expect(SyntaxKind::KW_IS, "`is`");
                parse_type(p);
                if !p.eat(SyntaxKind::COMMA) {
                    break;
                }
            }
        } else {
            loop {
                parse_type(p);
                if !p.eat(SyntaxKind::COMMA) {
                    break;
                }
            }
        }
        m.complete(p, SyntaxKind::CLAUSE);
    }
}
