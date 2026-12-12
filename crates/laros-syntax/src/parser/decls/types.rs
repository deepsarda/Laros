//! Type expressions, type argument lists, and identifier definition/reference parsers.

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::parser::{BracketKind, Parser};

pub(crate) fn parse_return_type(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::KW_VOID) {
        let m = p.start();
        p.bump();
        m.complete(p, SyntaxKind::NAME_TYPE);
    } else {
        parse_type(p);
    }
}

pub(crate) fn parse_type(p: &mut Parser<'_>) {
    laros_base::maybe_grow(|| parse_type_inner(p));
}

fn parse_type_inner(p: &mut Parser<'_>) {
    let base = match p.current() {
        SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN
        | SyntaxKind::KW_NEVER
        | SyntaxKind::KW_SELF_TYPE => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::NAME_TYPE)
        }
        SyntaxKind::NAME => {
            let m = p.start();
            p.bump();
            while p.eat(SyntaxKind::DOT) {
                if p.at(SyntaxKind::NAME) {
                    p.bump();
                } else {
                    p.error_here(
                        Code::S020,
                        [
                            Arg::Text("expected type name after `.`".into()),
                            Arg::Text(
                                "Write a qualified type like `Stripe.Checkout.Session`.".into(),
                            ),
                        ],
                    );
                    break;
                }
            }
            if p.at(SyntaxKind::LT) && !p.current_break_before() {
                parse_type_arg_list(p);
            }
            m.complete(p, SyntaxKind::NAME_TYPE)
        }
        SyntaxKind::L_PAREN => {
            if p.check_and_skip_excess_nesting(SyntaxKind::L_PAREN, SyntaxKind::R_PAREN) {
                let m = p.start();
                m.complete(p, SyntaxKind::ERROR)
            } else {
                let m = p.start();
                p.bump();
                p.nesting_depth += 1;
                p.bracket_stack.push(BracketKind::Paren);
                let mut count = 0usize;
                while !p.at(SyntaxKind::R_PAREN) && !p.at(SyntaxKind::EOF) {
                    parse_type(p);
                    count += 1;
                    if !p.eat(SyntaxKind::COMMA) {
                        break;
                    }
                }
                p.bracket_stack.pop();
                p.nesting_depth -= 1;
                p.expect(SyntaxKind::R_PAREN, "`)`");
                if p.eat(SyntaxKind::FAT_ARROW) {
                    parse_return_type(p);
                    m.complete(p, SyntaxKind::FUNCTION_TYPE)
                } else {
                    if count != 1 {
                        p.error_here(
                            Code::S020,
                            [
                                Arg::Text("expected `=>` for function type".into()),
                                Arg::Text("Write `(T, U) => ReturnType`.".into()),
                            ],
                        );
                    }
                    m.complete(p, SyntaxKind::PAREN_TYPE)
                }
            }
        }
        _ => {
            let m = p.start();
            let found = p.current_text();
            p.error_here(
                Code::S020,
                [
                    Arg::Text(format!("expected a type, found `{found}`").into()),
                    Arg::Text("Write a type such as `string`, `number`, or `List<T>`.".into()),
                ],
            );
            m.complete(p, SyntaxKind::ERROR)
        }
    };

    if p.at(SyntaxKind::QUESTION) {
        let wrap = base.precede(p);
        p.bump();
        wrap.complete(p, SyntaxKind::NULLABLE_TYPE);
    }
}

pub(crate) fn parse_type_arg_list(p: &mut Parser<'_>) {
    if p.check_and_skip_excess_nesting(SyntaxKind::LT, SyntaxKind::GT) {
        return;
    }
    let m = p.start();
    p.bump(); // `<`
    p.nesting_depth += 1;
    while !p.at(SyntaxKind::GT) && !p.at(SyntaxKind::EOF) {
        if p.at_enclosing_close_bracket() {
            break;
        }
        parse_return_type(p);
        if !p.eat(SyntaxKind::COMMA) {
            break;
        }
    }
    p.nesting_depth -= 1;
    if p.expect(SyntaxKind::GT, "`>`") {
        // `>` that closes type arguments can end a statement (`docs/design.md:7300`).
        p.last_token_can_end_stmt = true;
    }
    m.complete(p, SyntaxKind::TYPE_ARG_LIST);
}

pub(crate) fn parse_name_def(p: &mut Parser<'_>) {
    let m = p.start();
    if p.at(SyntaxKind::NAME) || p.current().is_reserved_keyword() {
        p.bump();
        m.complete(p, SyntaxKind::NAME_DEF);
    } else {
        let found = p.current_text();
        p.error_here(
            Code::S020,
            [
                Arg::Text(format!("expected a name, found `{found}`").into()),
                Arg::Text("Add a valid identifier name here.".into()),
            ],
        );
        m.complete(p, SyntaxKind::ERROR);
    }
}

pub(crate) fn parse_name_ref(p: &mut Parser<'_>) {
    let m = p.start();
    if p.at(SyntaxKind::NAME) || p.current().is_reserved_keyword() {
        p.bump();
        m.complete(p, SyntaxKind::NAME_REF);
    } else {
        let found = p.current_text();
        p.error_here(
            Code::S020,
            [
                Arg::Text(format!("expected a name, found `{found}`").into()),
                Arg::Text("Add a valid identifier name here.".into()),
            ],
        );
        m.complete(p, SyntaxKind::ERROR);
    }
}
