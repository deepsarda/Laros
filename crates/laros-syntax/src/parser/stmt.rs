//! Statement, block, `head`, and `style` block parsers.

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::{BracketKind, Parser, decls, expr};

/// Parses a code block `{ stmt* }`.
pub(crate) fn parse_block(p: &mut Parser<'_>) {
    parse_block_inner(p, false);
}

/// Parses a component, page, or layout body `{ head? stmt* style? }`.
pub(crate) fn parse_ui_body(p: &mut Parser<'_>) {
    parse_block_inner(p, true);
}

fn parse_block_inner(p: &mut Parser<'_>, is_ui_body: bool) {
    if p.check_and_skip_excess_nesting(SyntaxKind::L_BRACE, SyntaxKind::R_BRACE) {
        return;
    }
    let m = p.start();
    let open_offset = p.current_token_start();
    if !p.expect(SyntaxKind::L_BRACE, "`{`") {
        m.abandon(p);
        return;
    }

    p.nesting_depth += 1;
    p.bracket_stack.push(BracketKind::BlockBrace);
    p.last_token_can_end_stmt = false;

    parse_stmt_list_with_suspect(p, SyntaxKind::R_BRACE, is_ui_body, Some(open_offset));

    p.bracket_stack.pop();
    p.nesting_depth -= 1;

    if p.at(SyntaxKind::R_BRACE) {
        let close_offset = p.current_token_start();
        p.note_suspect_if_indented_mismatch(open_offset, close_offset);
        p.bump();
    } else {
        p.has_unclosed_construct = true;
        p.suspects.push(open_offset);
        p.error_at(
            Code::S021,
            crate::lexer::range_usize(open_offset, (open_offset + 1).min(p.text().len())),
            [
                Arg::Text("this `{`".into()),
                Arg::Text(String::new().into()),
                Arg::Text("Add a matching `}` to close this block.".into()),
            ],
        );
    }
    m.complete(p, SyntaxKind::BLOCK);
}

pub(crate) fn parse_stmt_list(p: &mut Parser<'_>, end_tok: SyntaxKind, is_ui_body: bool) {
    parse_stmt_list_with_suspect(p, end_tok, is_ui_body, None);
}

fn parse_stmt_list_with_suspect(
    p: &mut Parser<'_>,
    end_tok: SyntaxKind,
    is_ui_body: bool,
    open_offset: Option<usize>,
) {
    while !p.at(end_tok) && !p.at(SyntaxKind::EOF) {
        if let Some(open) = open_offset
            && p.should_close_suspect_by_indent(open, SyntaxKind::R_BRACE)
        {
            break;
        }
        if p.eat(SyntaxKind::SEMI) {
            p.last_token_can_end_stmt = false;
            continue;
        }

        // Recovery rule 2: never swallow an enclosing `)` or `]` inside a broken block.
        if p.at(SyntaxKind::R_PAREN) || p.at(SyntaxKind::R_BRACKET) {
            if p.at_enclosing_close_bracket() {
                break;
            }
            let found = p.current_text();
            let err_m = p.start();
            p.error_here(
                Code::S022,
                [
                    Arg::Text(format!("`{found}`").into()),
                    Arg::Text(String::new().into()),
                    Arg::Text(format!("Remove this stray `{found}`.").into()),
                ],
            );
            p.bump();
            err_m.complete(p, SyntaxKind::ERROR);
            continue;
        }

        // Line starting with `-` after a complete statement (`docs/design.md:7320, 28461`):
        // report S017 and still parse `-expr` as a new statement so its names resolve.
        if p.at(SyntaxKind::MINUS) && p.statement_ends_at_line_break(false) {
            let next_word = if p.nth(1) == SyntaxKind::NAME {
                p.nth_text(1).to_owned()
            } else {
                String::from("value")
            };
            p.error_here(Code::S017, [Arg::Text(next_word.into())]);
        }

        let before = p.offset();
        parse_stmt(p, is_ui_body);
        p.eat(SyntaxKind::SEMI);

        // Hard termination guarantee: every iteration MUST make forward progress.
        if p.offset() == before && !p.at(SyntaxKind::EOF) {
            p.error_bump(
                "unexpected token in block",
                "Remove this token or complete the statement.",
            );
        }
    }
}

pub(crate) fn parse_stmt(p: &mut Parser<'_>, is_ui_body: bool) {
    laros_base::maybe_grow(|| parse_stmt_inner(p, is_ui_body));
}

fn parse_stmt_inner(p: &mut Parser<'_>, is_ui_body: bool) {
    // Handle `@if`, `@for`, `@match` written in code mode (allowed; formatter strips `@`),
    // as well as attributes on local declarations (`@allow(...)`).
    if p.at(SyntaxKind::AT) {
        let next = p.nth(1);
        if matches!(
            next,
            SyntaxKind::KW_IF | SyntaxKind::KW_FOR | SyntaxKind::KW_MATCH
        ) && p.nth_is_contiguous_with_prev(1)
        {
            match next {
                SyntaxKind::KW_IF => {
                    parse_if_stmt(p, true);
                    return;
                }
                SyntaxKind::KW_FOR => {
                    parse_for_stmt(p, true);
                    return;
                }
                SyntaxKind::KW_MATCH => {
                    let m = p.start();
                    p.bump(); // `@`
                    expr::parse_match_expr(p);
                    m.complete(p, SyntaxKind::EXPR_STMT);
                    return;
                }
                _ => {}
            }
        }
    }

    match p.current() {
        SyntaxKind::KW_IF => {
            parse_if_stmt(p, false);
            return;
        }
        SyntaxKind::KW_FOR => {
            parse_for_stmt(p, false);
            return;
        }
        SyntaxKind::KW_WHILE => {
            parse_while_stmt(p);
            return;
        }
        SyntaxKind::KW_RETURN => {
            parse_return_stmt(p);
            return;
        }
        SyntaxKind::KW_BREAK => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::BREAK_STMT);
            return;
        }
        SyntaxKind::KW_CONTINUE => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::CONTINUE_STMT);
            return;
        }
        SyntaxKind::KW_FUNCTION => {
            let m = p.start();
            decls::parse_function_decl_body(p);
            m.complete(p, SyntaxKind::FUNCTION_DECL);
            return;
        }
        SyntaxKind::KW_MUT => {
            parse_value_decl(p);
            return;
        }
        SyntaxKind::AT => {
            // Attributed nested declaration (`@allow(...) function ...` or `@allow(...) Type x = ...`).
            let m = p.start();
            while p.at(SyntaxKind::AT) {
                decls::parse_attribute(p);
            }
            if p.at(SyntaxKind::KW_FUNCTION) {
                decls::parse_function_decl_body(p);
                m.complete(p, SyntaxKind::FUNCTION_DECL);
            } else {
                parse_value_decl_inner(p, true);
                m.complete(p, SyntaxKind::VALUE_DECL);
            }
            return;
        }
        _ => {}
    }

    // Contextual statement keywords.
    if p.at(SyntaxKind::NAME) {
        match p.current_text() {
            "head" if p.nth(1) == SyntaxKind::L_BRACE => {
                parse_head_block(p);
                return;
            }
            "style" if p.nth(1) == SyntaxKind::L_BRACE => {
                parse_style_block(p);
                return;
            }
            "derived" | "source"
                if !p.nth_break_before(1) && p.scan_type_lookahead(1).is_some() =>
            {
                parse_value_decl(p);
                return;
            }
            "url" | "local" if !p.nth_break_before(1) && p.nth(1) == SyntaxKind::KW_MUT => {
                parse_value_decl(p);
                return;
            }
            "ref" if !p.nth_break_before(1) && p.scan_type_lookahead(1).is_some() => {
                let m = p.start();
                p.bump(); // `ref`
                decls::parse_type(p);
                decls::parse_name_def(p);
                m.complete(p, SyntaxKind::REF_DECL);
                return;
            }
            "mount" if !p.nth_break_before(1) && p.scan_type_lookahead(1).is_some() => {
                parse_mount_decl(p);
                return;
            }
            "effect" if p.nth(1) == SyntaxKind::L_BRACE => {
                parse_effect_decl(p);
                return;
            }
            "after" if p.nth_is_contextual_kw(1, "response") && p.nth(2) == SyntaxKind::L_BRACE => {
                let m = p.start();
                p.bump(); // `after`
                p.bump(); // `response`
                parse_block(p);
                m.complete(p, SyntaxKind::AFTER_RESPONSE_STMT);
                return;
            }
            "assert" if !p.nth_break_before(1) && can_start_stmt_arg(p, 1) => {
                let m = p.start();
                p.bump();
                expr::parse_expr(p);
                m.complete(p, SyntaxKind::ASSERT_STMT);
                return;
            }
            "mock" if !p.nth_break_before(1) && p.nth(1) == SyntaxKind::NAME => {
                let m = p.start();
                p.bump(); // `mock`
                expr::parse_path_expr(p);
                while p.eat(SyntaxKind::DOT) {
                    decls::parse_name_ref(p);
                }
                p.expect(SyntaxKind::FAT_ARROW, "`=>`");
                expr::parse_expr(p);
                m.complete(p, SyntaxKind::MOCK_STMT);
                return;
            }
            "provide" if !p.nth_break_before(1) && can_start_stmt_arg(p, 1) => {
                let m = p.start();
                p.bump(); // `provide`
                expr::parse_expr(p);
                m.complete(p, SyntaxKind::PROVIDE_STMT);
                return;
            }
            _ => {}
        }
    }

    // Bare text at top level of a UI body (`Hello there` -> S024, `docs/design.md:28479`):
    // Two or more plain names on one line with no `=`, `(`, `.`, `<`, etc.
    if is_ui_body
        && p.at(SyntaxKind::NAME)
        && p.nth(1) == SyntaxKind::NAME
        && !p.nth_break_before(1)
        && !p.is_type_then_value_ident_with_init()
    {
        // Check that after `Name Name` there isn't `=` or `;` or `(` (which would be a declaration).
        let third = p.nth(2);
        let third_same_line = !p.nth_break_before(2);
        if third != SyntaxKind::EQ
            && third != SyntaxKind::L_PAREN
            && (third == SyntaxKind::EOF
                || !third_same_line
                || third == SyntaxKind::R_BRACE
                || third == SyntaxKind::NAME)
        {
            let m = p.start();
            let start_off = p.current_token_start();
            p.bump();
            while !p.at(SyntaxKind::EOF)
                && !p.current_break_before()
                && !p.at(SyntaxKind::R_BRACE)
                && !p.at(SyntaxKind::SEMI)
            {
                p.bump();
            }
            let end_off = p.offset();
            let phrase = p.text()[start_off..end_off].trim().to_owned();
            p.error_at(
                Code::S024,
                crate::lexer::range_usize(start_off, end_off),
                [Arg::Text(phrase.into())],
            );
            m.complete(p, SyntaxKind::ERROR);
            return;
        }
    }

    // Statement starting with `Type lowercase_name` -> ValueDecl!
    // Also: `Uppercase < ...` at statement start always opens type arguments (`docs/design.md:28470`).
    if p.is_type_then_value_ident() || is_upper_type_args_stmt_start(p) {
        parse_value_decl(p);
        return;
    }

    // Otherwise: expression statement OR assignment statement (`target op= expr`).
    let m = p.start();
    let _lhs = expr::parse_expr(p);
    if matches!(
        p.current(),
        SyntaxKind::EQ
            | SyntaxKind::PLUS_EQ
            | SyntaxKind::MINUS_EQ
            | SyntaxKind::STAR_EQ
            | SyntaxKind::SLASH_EQ
            | SyntaxKind::PERCENT_EQ
    ) && !p.statement_ends_at_line_break(false)
    {
        p.bump();
        expr::parse_expr(p);
        m.complete(p, SyntaxKind::ASSIGN_STMT);
    } else {
        m.complete(p, SyntaxKind::EXPR_STMT);
    }
}

fn is_upper_type_args_stmt_start(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return false;
    }
    let is_upper = p
        .current_text()
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_uppercase);
    is_upper && p.nth(1) == SyntaxKind::LT && !p.nth_break_before(1)
}

fn can_start_stmt_arg(p: &mut Parser<'_>, idx: usize) -> bool {
    match p.nth(idx) {
        SyntaxKind::L_PAREN => !p.nth_is_contiguous_with_prev(idx),
        SyntaxKind::NAME
        | SyntaxKind::NUMBER
        | SyntaxKind::DURATION_LIT
        | SyntaxKind::SIZE_LIT
        | SyntaxKind::PERCENT_LIT
        | SyntaxKind::STRING_OPEN
        | SyntaxKind::MULTILINE_STRING_OPEN
        | SyntaxKind::BAD_STRING
        | SyntaxKind::TAGGED_STRING_NAME
        | SyntaxKind::KW_TRUE
        | SyntaxKind::KW_FALSE
        | SyntaxKind::KW_NULL
        | SyntaxKind::KW_NOTHING
        | SyntaxKind::KW_NOT_FOUND
        | SyntaxKind::KW_SELF
        | SyntaxKind::KW_IF
        | SyntaxKind::KW_MATCH
        | SyntaxKind::KW_AWAIT
        | SyntaxKind::BANG
        | SyntaxKind::MINUS
        | SyntaxKind::L_BRACKET
        | SyntaxKind::L_BRACE
        | SyntaxKind::LT => true,
        _ => false,
    }
}

impl Parser<'_> {
    fn is_type_then_value_ident_with_init(&mut self) -> bool {
        let Some(after_ty) = self.scan_type_lookahead(0) else {
            return false;
        };
        self.nth(after_ty) == SyntaxKind::NAME
            && self
                .nth_text(after_ty)
                .as_bytes()
                .first()
                .is_some_and(|&b| b.is_ascii_lowercase() || b == b'_')
            && self.nth(after_ty + 1) == SyntaxKind::EQ
    }
}

pub(crate) fn parse_value_decl(p: &mut Parser<'_>) {
    let m = p.start();
    parse_value_decl_inner(p, true);
    m.complete(p, SyntaxKind::VALUE_DECL);
}

pub(crate) fn parse_value_decl_inner(p: &mut Parser<'_>, allow_url_no_init: bool) {
    let mut is_url_mut = false;
    if p.at_contextual_kw("url") && p.nth(1) == SyntaxKind::KW_MUT {
        p.bump();
        p.bump();
        is_url_mut = true;
    } else if p.at_contextual_kw("local") && p.nth(1) == SyntaxKind::KW_MUT {
        p.bump();
        p.bump();
    } else if p.at(SyntaxKind::KW_MUT)
        || p.at_contextual_kw("derived")
        || p.at_contextual_kw("source")
    {
        p.bump();
    }

    decls::parse_type(p);
    let name_range = p.current_range();
    let name_str = if p.at(SyntaxKind::NAME) {
        p.current_text().to_owned()
    } else {
        String::new()
    };
    decls::parse_name_def(p);

    if p.eat(SyntaxKind::EQ) {
        expr::parse_expr(p);
    } else if !(allow_url_no_init && is_url_mut) && !name_str.is_empty() {
        p.error_at(Code::S032, name_range, [Arg::Text(name_str.into())]);
    }
}

fn parse_mount_decl(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `mount`
    decls::parse_type(p);
    decls::parse_name_def(p);
    if p.expect(SyntaxKind::EQ, "`=`") {
        expr::parse_expr(p);
    }
    if p.at_contextual_kw("cleanup") && p.nth(1) == SyntaxKind::L_BRACE {
        let cm = p.start();
        p.bump();
        parse_block(p);
        cm.complete(p, SyntaxKind::CLEANUP_CLAUSE);
    }
    m.complete(p, SyntaxKind::MOUNT_DECL);
}

fn parse_effect_decl(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `effect`
    parse_block(p);
    if p.at_contextual_kw("cleanup") && p.nth(1) == SyntaxKind::L_BRACE {
        let cm = p.start();
        p.bump();
        parse_block(p);
        cm.complete(p, SyntaxKind::CLEANUP_CLAUSE);
    }
    m.complete(p, SyntaxKind::EFFECT_DECL);
}

/// Parses `if (cond) { ... } else if (cond2) { ... } else { ... }` iteratively
/// so long `else if` chains never grow the Rust call stack (`docs/design.md:28563`).
pub(crate) fn parse_if_stmt(p: &mut Parser<'_>, leading_at: bool) {
    let mut open_markers = Vec::new();
    let mut is_first = true;

    loop {
        let m = p.start();
        if is_first && leading_at {
            p.bump(); // `@`
        }
        is_first = false;

        p.bump(); // `if`
        if p.expect(SyntaxKind::L_PAREN, "`(`") {
            p.bracket_stack.push(BracketKind::Paren);
            expr::parse_expr(p);
            p.bracket_stack.pop();
            p.expect(SyntaxKind::R_PAREN, "`)`");
        }
        parse_block(p);
        open_markers.push(m);

        if p.eat(SyntaxKind::KW_ELSE) {
            if p.at(SyntaxKind::KW_IF) {
                continue;
            }
            parse_block(p);
        }
        break;
    }

    for m in open_markers.into_iter().rev() {
        m.complete(p, SyntaxKind::IF_STMT);
    }
}

pub(crate) fn parse_for_stmt(p: &mut Parser<'_>, leading_at: bool) {
    let m = p.start();
    if leading_at {
        p.bump(); // `@`
    }
    p.bump(); // `for`
    if p.expect(SyntaxKind::L_PAREN, "`(`") {
        p.bracket_stack.push(BracketKind::Paren);
        decls::parse_type(p);
        decls::parse_name_def(p);
        if !p.eat_contextual_kw("of") {
            p.error_here(
                Code::S020,
                [
                    Arg::Text("expected `of` in `for` loop header".into()),
                    Arg::Text("Write `for (Type item of list) { ... }`.".into()),
                ],
            );
        }
        expr::parse_expr(p);
        if p.eat(SyntaxKind::SEMI) {
            if !p.eat_contextual_kw("key") {
                p.error_here(
                    Code::S020,
                    [
                        Arg::Text("expected `key` after `;` in `for` header".into()),
                        Arg::Text("Write `; key item.id`.".into()),
                    ],
                );
            }
            expr::parse_expr(p);
        }
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_PAREN, "`)`");
    }
    parse_block(p);
    m.complete(p, SyntaxKind::FOR_STMT);
}

fn parse_while_stmt(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `while`
    if p.expect(SyntaxKind::L_PAREN, "`(`") {
        p.bracket_stack.push(BracketKind::Paren);
        expr::parse_expr(p);
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_PAREN, "`)`");
    }
    parse_block(p);
    m.complete(p, SyntaxKind::WHILE_STMT);
}

fn parse_return_stmt(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `return`
    if !p.at(SyntaxKind::EOF)
        && !p.at(SyntaxKind::R_BRACE)
        && !p.at(SyntaxKind::SEMI)
        && !p.current_break_before()
    {
        expr::parse_expr(p);
    }
    m.complete(p, SyntaxKind::RETURN_STMT);
}

fn parse_head_block(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `head`
    if p.expect(SyntaxKind::L_BRACE, "`{`") {
        p.bracket_stack.push(BracketKind::BlockBrace);
        while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
            if p.eat(SyntaxKind::SEMI) || p.eat(SyntaxKind::COMMA) {
                continue;
            }
            let before = p.offset();
            let entry = p.start();
            if p.at(SyntaxKind::NAME) && p.nth(1) == SyntaxKind::COLON {
                decls::parse_name_ref(p);
                p.bump(); // `:`
                expr::parse_expr(p);
            } else {
                expr::parse_expr(p);
            }
            entry.complete(p, SyntaxKind::HEAD_ENTRY);
            p.eat(SyntaxKind::COMMA);
            p.eat(SyntaxKind::SEMI);
            p.ensure_progress(
                before,
                "unexpected token in `head` block",
                "Write a head entry like `title: \"Home\"`.",
            );
        }
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_BRACE, "`}`");
    }
    m.complete(p, SyntaxKind::HEAD_BLOCK);
}

fn parse_style_block(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `style`
    let open_offset = p.current_token_start();
    if !p.expect(SyntaxKind::L_BRACE, "`{`") {
        m.complete(p, SyntaxKind::STYLE_BLOCK);
        return;
    }

    p.switch_mode(Mode::Css);
    let mut brace_depth = 1usize;
    while !p.at(SyntaxKind::EOF) {
        match p.current() {
            SyntaxKind::CSS_L_BRACE => {
                brace_depth += 1;
                p.bump();
            }
            SyntaxKind::CSS_R_BRACE => {
                brace_depth -= 1;
                if brace_depth == 0 {
                    p.bump_remap(Some(SyntaxKind::R_BRACE));
                    break;
                }
                p.bump();
            }
            _ => p.bump(),
        }
    }
    if brace_depth > 0 {
        p.has_unclosed_construct = true;
        p.error_at(
            Code::S021,
            crate::lexer::range_usize(open_offset, (open_offset + 1).min(p.text().len())),
            [
                Arg::Text("this `style {`".into()),
                Arg::Text(String::new().into()),
                Arg::Text("Add a closing `}` for the `style` block.".into()),
            ],
        );
    }
    p.switch_mode(Mode::Code);
    m.complete(p, SyntaxKind::STYLE_BLOCK);
}
