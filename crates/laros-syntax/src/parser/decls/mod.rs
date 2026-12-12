//! Top-level file, import, attribute, type, parameter, and declaration parsers.

mod config_tokens;
mod items;
mod types;

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::parser::{BracketKind, Parser, expr, stmt};

pub(crate) use self::config_tokens::parse_config_entries;
pub(crate) use self::items::{parse_attribute, parse_function_decl_body, parse_param_list};
pub(crate) use self::types::{
    parse_name_def, parse_name_ref, parse_return_type, parse_type, parse_type_arg_list,
};

/// Parses a complete Laros file (`SOURCE_FILE`).
pub(crate) fn parse_source_file(p: &mut Parser<'_>) {
    let m = p.start();

    while !p.at(SyntaxKind::EOF) {
        if p.at(SyntaxKind::SEMI) {
            p.bump();
            continue;
        }
        if p.at(SyntaxKind::KW_IMPORT) {
            parse_import_decl(p);
        } else {
            parse_file_item(p);
        }
    }

    p.consume_eof_trivia();
    m.complete(p, SyntaxKind::SOURCE_FILE);
}

fn parse_import_decl(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `import`

    if p.at(SyntaxKind::STRING_OPEN) || p.at(SyntaxKind::BAD_STRING) {
        // Side-effect / stylesheet import: `import "pkg/file.css"`
        expr::parse_string_expr(p);
    } else {
        if p.at(SyntaxKind::L_BRACE) {
            let list = p.start();
            p.bump();
            p.bracket_stack.push(BracketKind::BlockBrace);
            while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
                parse_import_spec(p);
                if !p.eat(SyntaxKind::COMMA) {
                    break;
                }
            }
            p.bracket_stack.pop();
            p.expect(SyntaxKind::R_BRACE, "`}`");
            list.complete(p, SyntaxKind::IMPORT_LIST);
        } else if p.at(SyntaxKind::STAR) {
            let spec = p.start();
            p.bump(); // `*`
            if p.eat_contextual_kw("as") {
                parse_name_def(p);
            } else {
                p.error_here(
                    Code::S020,
                    [
                        Arg::Text("expected `as` after `*` in import".into()),
                        Arg::Text("Write `import * as name from \"...\"`.".into()),
                    ],
                );
            }
            spec.complete(p, SyntaxKind::IMPORT_SPEC);
        } else if p.at(SyntaxKind::NAME) {
            let spec = p.start();
            parse_name_def(p);
            spec.complete(p, SyntaxKind::IMPORT_SPEC);
        }

        if !p.eat_contextual_kw("from") {
            p.error_here(
                Code::S020,
                [
                    Arg::Text("expected `from` in import declaration".into()),
                    Arg::Text("Write `import { ... } from \"...\"`.".into()),
                ],
            );
        }
        if p.at(SyntaxKind::STRING_OPEN) || p.at(SyntaxKind::BAD_STRING) {
            expr::parse_string_expr(p);
        } else {
            p.error_here(
                Code::S020,
                [
                    Arg::Text("expected module path string after `from`".into()),
                    Arg::Text("Add the quoted module path after `from`.".into()),
                ],
            );
        }
    }

    p.eat(SyntaxKind::SEMI);
    m.complete(p, SyntaxKind::IMPORT_DECL);
}

fn parse_import_spec(p: &mut Parser<'_>) {
    let m = p.start();
    if p.at(SyntaxKind::STRING_OPEN) || p.at(SyntaxKind::BAD_STRING) {
        expr::parse_string_expr(p);
    } else if p.at(SyntaxKind::NAME) || p.current().is_reserved_keyword() {
        parse_name_def(p);
    } else {
        p.error_bump(
            "expected imported name",
            "Write an identifier or string name.",
        );
        m.abandon(p);
        return;
    }

    if p.eat_contextual_kw("as") {
        parse_name_def(p);
    }
    m.complete(p, SyntaxKind::IMPORT_SPEC);
}

/// Parses either a top-level declaration (with optional attributes + `export`/`expose`)
/// or a top-level setup statement (`pkg.setting = value` / `pkg.init(...)`).
fn parse_file_item(p: &mut Parser<'_>) {
    let m = p.start();

    let has_attrs = p.at(SyntaxKind::AT);
    while p.at(SyntaxKind::AT) {
        parse_attribute(p);
    }

    let has_vis = p.eat(SyntaxKind::KW_EXPORT) || p.eat(SyntaxKind::KW_EXPOSE);

    if let Some(kind) = dispatch_declaration_after_prefix(p) {
        p.eat(SyntaxKind::SEMI);
        m.complete(p, kind);
        return;
    }

    // Top-level constant declaration (`Type name = expr`) or setup statement.
    if !has_attrs && !has_vis {
        if p.is_type_then_value_ident() {
            stmt::parse_value_decl_inner(p, false);
            p.eat(SyntaxKind::SEMI);
            m.complete(p, SyntaxKind::CONST_DECL);
            return;
        }
        // Setup statement: expression or assignment at top level.
        if can_start_setup_stmt(p) {
            let lhs = expr::parse_expr(p);
            if matches!(
                p.current(),
                SyntaxKind::EQ
                    | SyntaxKind::PLUS_EQ
                    | SyntaxKind::MINUS_EQ
                    | SyntaxKind::STAR_EQ
                    | SyntaxKind::SLASH_EQ
                    | SyntaxKind::PERCENT_EQ
            ) {
                p.bump();
                expr::parse_expr(p);
            }
            let _ = lhs;
            p.eat(SyntaxKind::SEMI);
            m.complete(p, SyntaxKind::SETUP_STMT);
            return;
        }
    } else if p.is_type_then_value_ident() {
        stmt::parse_value_decl_inner(p, false);
        p.eat(SyntaxKind::SEMI);
        m.complete(p, SyntaxKind::CONST_DECL);
        return;
    }

    // Recovery: wrap unexpected top-level tokens up to next top-level recovery point.
    if !p.at(SyntaxKind::EOF) {
        let found = p.current_text();
        p.error_here(
            Code::S020,
            [
                Arg::Text(format!("unexpected `{found}` at top level of file").into()),
                Arg::Text("Expected an import, declaration, or setup statement.".into()),
            ],
        );
        p.bump();
        while !p.at(SyntaxKind::EOF) && !at_top_level_recovery(p) {
            p.bump();
        }
    }
    m.complete(p, SyntaxKind::ERROR);
}

fn at_top_level_recovery(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::KW_IMPORT
            | SyntaxKind::AT
            | SyntaxKind::KW_EXPORT
            | SyntaxKind::KW_EXPOSE
            | SyntaxKind::KW_FUNCTION
    ) || is_decl_contextual_keyword(p)
}

pub(crate) fn is_decl_contextual_keyword(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return false;
    }
    matches!(
        p.current_text(),
        "component"
            | "page"
            | "layout"
            | "store"
            | "record"
            | "union"
            | "newtype"
            | "interface"
            | "impl"
            | "collection"
            | "tag"
            | "session"
            | "cookie"
            | "metric"
            | "config"
            | "tokens"
            | "theme"
            | "test"
            | "messages"
    )
}

fn can_start_setup_stmt(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
}

fn dispatch_declaration_after_prefix(p: &mut Parser<'_>) -> Option<SyntaxKind> {
    if p.at(SyntaxKind::KW_FUNCTION) {
        parse_function_decl_body(p);
        return Some(SyntaxKind::FUNCTION_DECL);
    }
    if !p.at(SyntaxKind::NAME) {
        return None;
    }
    match p.current_text() {
        "component" => {
            items::parse_ui_decl_body(p, true);
            Some(SyntaxKind::COMPONENT_DECL)
        }
        "page" => {
            items::parse_ui_decl_body(p, false);
            Some(SyntaxKind::PAGE_DECL)
        }
        "layout" => {
            items::parse_ui_decl_body(p, false);
            Some(SyntaxKind::LAYOUT_DECL)
        }
        "store" => {
            items::parse_store_decl_body(p);
            Some(SyntaxKind::STORE_DECL)
        }
        "record" => {
            items::parse_record_decl_body(p);
            Some(SyntaxKind::RECORD_DECL)
        }
        "union" => {
            items::parse_union_decl_body(p);
            Some(SyntaxKind::UNION_DECL)
        }
        "newtype" => {
            items::parse_newtype_decl_body(p);
            Some(SyntaxKind::NEWTYPE_DECL)
        }
        "interface" => {
            items::parse_interface_decl_body(p);
            Some(SyntaxKind::INTERFACE_DECL)
        }
        "impl" => {
            items::parse_impl_decl_body(p);
            Some(SyntaxKind::IMPL_DECL)
        }
        "collection" => {
            items::parse_collection_decl_body(p);
            Some(SyntaxKind::COLLECTION_DECL)
        }
        "tag" => {
            items::parse_tag_decl_body(p);
            Some(SyntaxKind::TAG_DECL)
        }
        "session" => {
            p.bump();
            parse_type(p);
            Some(SyntaxKind::SESSION_DECL)
        }
        "cookie" => {
            p.bump();
            parse_type(p);
            parse_name_def(p);
            Some(SyntaxKind::COOKIE_DECL)
        }
        "metric" => {
            p.bump();
            parse_type(p);
            parse_name_def(p);
            Some(SyntaxKind::METRIC_DECL)
        }
        "config" => {
            p.bump();
            if p.expect(SyntaxKind::L_BRACE, "`{`") {
                p.bracket_stack.push(BracketKind::BlockBrace);
                parse_config_entries(p, SyntaxKind::R_BRACE);
                p.bracket_stack.pop();
                p.expect(SyntaxKind::R_BRACE, "`}`");
            }
            Some(SyntaxKind::CONFIG_DECL)
        }
        "tokens" => {
            config_tokens::parse_tokens_or_theme_body(p, false);
            Some(SyntaxKind::TOKENS_DECL)
        }
        "theme" => {
            config_tokens::parse_tokens_or_theme_body(p, true);
            Some(SyntaxKind::THEME_DECL)
        }
        "test" => {
            p.bump();
            if p.at(SyntaxKind::STRING_OPEN) || p.at(SyntaxKind::BAD_STRING) {
                expr::parse_string_expr(p);
            } else {
                p.error_here(
                    Code::S020,
                    [
                        Arg::Text("expected test name string after `test`".into()),
                        Arg::Text("Write `test \"name\" { ... }`.".into()),
                    ],
                );
            }
            stmt::parse_block(p);
            Some(SyntaxKind::TEST_DECL)
        }
        _ => None,
    }
}
