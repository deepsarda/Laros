//! Statement and block parsers (Compiler → 10. The front end → The parser → Where the grammar alone
//! can't choose).

mod bare_for;
mod bodies;
mod body_blocks;
mod borrowed;
mod control;
mod decl;
mod for_loop;
mod foreign_decl;
mod foreign_function;
mod foreign_type;
mod junk;
mod leading_minus;
mod misplaced;
mod misread;
mod parts;
mod void_value;

use laros_base::TextRange;
use laros_diagnostics::{Code, NoteId};

use self::leading_minus::LeadingMinus;
use crate::SyntaxKind;
use crate::parser::lines::LineItems;
use crate::parser::{CompletedMarker, Nest, Parser, decls, expr, markup, note, token};

pub(crate) use control::{
    at_unclosed_header_end, eat_stray_at, parse_body_after, parse_condition, report_stray_at,
    stray_at_keyword,
};
pub(crate) use decl::{
    ValueSite, at_assignment, at_value_modifier, parse_upper_type_args_decl_inner,
    parse_value_decl_inner, starts_statement_only,
};

pub(crate) use for_loop::{
    at_item_taken_apart, parse_for_header, parse_for_stmt, parse_for_with_parts,
};
pub(crate) use foreign_decl::parse_foreign_declaration;
pub(crate) use foreign_function::{foreign_function_at, parse_foreign_function};
pub(crate) use junk::{at_text_line, parse_text_line};
pub(crate) use leading_minus::refuse_minus_below;

/// What a list of statements belongs to: it decides what a few statement starts are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StmtList {
    /// A code block, or a snippet's statements.
    Code,
    /// A component's, page's or layout's body, or the block of an `if` or a `for` there: it
    /// produces markup, so a line of bare words is text that should be markup (`S024`).
    UiBody,
    /// An `@{ }`: constants, then its value (Language specification → Markup → Inserting values).
    /// Whatever isn't a declaration is that value, so an `if` there is an `IF_EXPR`, never an
    /// `IF_STMT`.
    Insertion,
}

impl StmtList {
    /// What the blocks of an `if` or a `for` in the list hold.
    const fn of_branch(self) -> Self {
        match self {
            Self::UiBody => Self::UiBody,
            Self::Code | Self::Insertion => Self::Code,
        }
    }
}

/// Parses a code block `{ stmt* }`.
pub(crate) fn parse_block(p: &mut Parser<'_>) {
    parse_block_inner(p, StmtList::Code);
}

/// Parses a test's body. Anywhere inside a `test` declaration, a lambda's or a nested
/// block's included, `assert`, `mock` and `provide` at a statement's start are read as
/// the statements, so `infer` can report one that stands where it can't; outside every
/// `test` declaration they're names (Language specification → Statements → Statements in a test,
/// rule 1).
pub(crate) fn parse_test_body(p: &mut Parser<'_>) {
    let ctx = p.ctx().test_stmts();
    p.with_ctx(ctx, |p| parse_block_inner(p, StmtList::Code));
}

/// Parses a component, page, or layout body `{ head? stmt* style? }`.
pub(crate) fn parse_ui_body(p: &mut Parser<'_>) {
    parse_block_inner(p, StmtList::UiBody);
}

fn parse_block_inner(p: &mut Parser<'_>, list: StmtList) {
    if !p.at(SyntaxKind::L_BRACE) {
        p.error_expected(token("{"));
        return;
    }
    p.nested_node(Nest::Block, |p| parse_block_contents(p, list));
}

fn parse_block_contents(p: &mut Parser<'_>, list: StmtList) -> CompletedMarker {
    let m = p.start();
    let open = p.current_range();
    p.bump(); // `{`
    p.last_token_can_end_stmt = false;

    parse_stmt_list(p, SyntaxKind::R_BRACE, list);
    close_block(p, open);
    m.complete(p, SyntaxKind::BLOCK)
}

/// Eats the `}` of the block opened at `open`, or reports the block as never closed.
pub(crate) fn close_block(p: &mut Parser<'_>, open: TextRange) {
    if p.at(SyntaxKind::R_BRACE) {
        let close_offset = p.current_token_start();
        p.note_close(usize::from(open.start()), close_offset);
        p.bump();
    } else {
        let opener = p.quote(open);
        let closer = note(NoteId::CloseBlock);
        p.report_unclosed(open, Code::S021, [opener, closer]);
    }
}

/// Statements up to `end_tok`: a block's, an `@{ }`'s, or a snippet's.
pub(crate) fn parse_stmt_list(p: &mut Parser<'_>, end_tok: SyntaxKind, list: StmtList) {
    parse_stmts_after(p, end_tok, list, LineItems::default());
}

/// The rest of a list of statements, up to `end_tok`, after the ones `lines` has checked: the
/// first statement of braces that may be a map is read before it's known to be one.
pub(crate) fn parse_stmts_after(
    p: &mut Parser<'_>,
    end_tok: SyntaxKind,
    list: StmtList,
    mut lines: LineItems,
) {
    // A statement takes the `;` after it. After anything else, a `;` here ends that.
    let mut semi_ends_item = false;
    while !p.at(end_tok) && !p.at(SyntaxKind::EOF) {
        // A closing tag that belongs to the markup around the code ends the text here. Any other
        // closes nothing (Language specification → Markup → Tags, rule 5).
        if p.at_any_closing_tag() {
            markup::parse_closing_tag_in_code(p);
            lines.separated();
            semi_ends_item = true;
            continue;
        }
        if p.at(SyntaxKind::SEMI) {
            if semi_ends_item {
                p.bump();
                lines.separated();
                semi_ends_item = false;
            } else {
                lines.skip_extra_semis(p, NoteId::AStatement);
            }
            continue;
        }

        // Recovery rule 2: never swallow an enclosing `)` or `]` inside a broken block.
        if matches!(p.current(), SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET)
            && p.at_enclosing_close_bracket()
        {
            break;
        }
        if p.at_stray_close().is_some() {
            // What follows is read as if it weren't there (rule 2).
            let line_can_end = p.last_token_can_end_stmt;
            let err_m = p.start();
            p.report_stray_close();
            p.bump();
            err_m.complete(p, SyntaxKind::ERROR);
            p.last_token_can_end_stmt = line_can_end;
            lines.separated();
            semi_ends_item = true;
            continue;
        }

        // It's still a statement of its own, so its names resolve.
        let leading_minus = LeadingMinus::at_cursor(p);

        if !at_stmt_start(p) {
            junk::skip_junk_run(p, end_tok, lines.after_clean_item());
            lines.separated();
            semi_ends_item = true;
            continue;
        }
        let goes_on_line = !p.current_break_before() && p.last_token_can_end_stmt;
        let element = p.at(SyntaxKind::LT);
        let before = p.checkpoint();
        let item = lines.start(p);
        if goes_on_line && junk::at_leftover_words(p) {
            junk::skip_leftover_words(p);
        } else {
            parse_stmt(p, list);
        }
        if p.at_swallowed_brace() {
            // `save("x) {`: no statement took the block, so it's a part of the string's mistake.
            let block = p.start();
            parse_block_inner(p, list.of_branch());
            block.complete(p, SyntaxKind::ERROR);
        }
        let read = p.span_since(before);
        lines.finish(p, item, NoteId::AnotherStatement);
        if let Some(leading_minus) = leading_minus {
            leading_minus.report(p, read);
        }
        semi_ends_item = false;

        if list == StmtList::UiBody
            && element
            && p.last_token_can_end_stmt
            && !p.current_break_before()
            && junk::at_text_after_element(p)
        {
            junk::parse_text_line(p);
            lines.separated();
            semi_ends_item = true;
        }

        // Every iteration makes progress, even where a statement start took nothing.
        if !p.consumed_since(before) && !p.at(SyntaxKind::EOF) {
            junk::skip_junk_run(p, end_tok, false);
            lines.separated();
            semi_ends_item = true;
        }
    }
}

/// Whether a statement can start at the cursor: a value, a declaration's type, or a word or
/// `@` that starts one.
pub(super) fn at_stmt_start(p: &mut Parser<'_>) -> bool {
    expr::at_expr_start(p)
        || decls::at_type_start(p)
        || (p.at(SyntaxKind::KW_VOID) && foreign_decl::at_foreign_declaration(p))
        || matches!(
            p.current(),
            SyntaxKind::KW_FOR
                | SyntaxKind::KW_WHILE
                | SyntaxKind::KW_RETURN
                | SyntaxKind::KW_BREAK
                | SyntaxKind::KW_CONTINUE
                | SyntaxKind::KW_FUNCTION
                | SyntaxKind::KW_MUT
                | SyntaxKind::KW_ELSE
                | SyntaxKind::KW_IMPORT
                | SyntaxKind::KW_EXPORT
                | SyntaxKind::KW_EXPOSE
                | SyntaxKind::AT
        )
}

/// Parses one statement of `list`.
///
/// What isn't Laros is told before what is, wherever it starts like a declaration or an
/// expression: those would take its first word and leave the rest as another mistake.
pub(crate) fn parse_stmt(p: &mut Parser<'_>, list: StmtList) {
    if list == StmtList::Insertion && is_if_start(p) {
        parse_expr_or_assign_stmt(p);
        return;
    }
    if parse_keyword_stmt(p, list) {
        return;
    }
    if misplaced::at_top_level_item(p, list) {
        misplaced::parse_top_level_item(p);
        return;
    }
    if parse_foreign_stmt(p, list)
        || parse_contextual_stmt(p)
        || misplaced::parse_misplaced(p, list)
        || borrowed::parse_borrowed_stmt(p, list)
    {
        return;
    }
    if list == StmtList::UiBody && junk::at_text_line(p) {
        junk::parse_text_line(p);
        return;
    }
    // `new Foo(1)` and `a and b` look like a type or a word before a name.
    if expr::at_foreign_word(p) {
        parse_expr_or_assign_stmt(p);
        return;
    }
    // Statement starting with `Type lowercase_name` -> ValueDecl. An uppercase name
    // followed by `<` always opens type arguments here (Language specification → Markup → Modes →
    // Where a tag can start; Compiler → 10. The front end → The parser → Where the grammar alone
    // can't choose).
    if p.is_type_then_value_ident() || decl::at_type_with_no_name(p) {
        decl::parse_value_decl(p);
    } else if decl::at_misnamed_constant(p) {
        decl::parse_misnamed_constant(p);
    } else if is_upper_type_args_stmt_start(p) {
        decl::parse_upper_type_args_stmt(p);
    } else if junk::at_apostrophe(p) {
        junk::skip_words_with_apostrophe(p);
    } else if junk::at_word_before_value(p, list) {
        junk::skip_word(p);
    } else {
        parse_expr_or_assign_stmt(p);
    }
}

/// A declaration written as in another language, if one stands at the cursor.
fn parse_foreign_stmt(p: &mut Parser<'_>, list: StmtList) -> bool {
    let m = p.start();
    match foreign_decl::parse_in_list(p, ValueSite::Body, list) {
        Some(kind) => {
            m.complete(p, kind);
            true
        }
        None => {
            m.abandon(p);
            false
        }
    }
}

/// `if`, or the refused `@if` read as one (`S034`).
fn is_if_start(p: &mut Parser<'_>) -> bool {
    stray_at_keyword(p).unwrap_or_else(|| p.current()) == SyntaxKind::KW_IF
}

/// Statements that start with a reserved keyword, `@` and a keyword (`S034`), or
/// attributes.
fn parse_keyword_stmt(p: &mut Parser<'_>, list: StmtList) -> bool {
    let keyword = stray_at_keyword(p).unwrap_or_else(|| p.current());
    match keyword {
        SyntaxKind::KW_IF => control::parse_if_stmt(p, list.of_branch()),
        SyntaxKind::KW_FOR => for_loop::parse_for_stmt_in(p, list.of_branch()),
        SyntaxKind::KW_MATCH => {
            let m = p.start();
            eat_stray_at(p);
            expr::parse_match_stmt(p, list.of_branch());
            m.complete(p, SyntaxKind::EXPR_STMT);
        }
        SyntaxKind::KW_WHILE => control::parse_while_stmt(p),
        SyntaxKind::KW_ELSE => control::parse_orphan_else(p, list.of_branch()),
        SyntaxKind::KW_RETURN => control::parse_return_stmt(p),
        SyntaxKind::KW_BREAK | SyntaxKind::KW_CONTINUE => {
            let kind = if keyword == SyntaxKind::KW_BREAK {
                SyntaxKind::BREAK_STMT
            } else {
                SyntaxKind::CONTINUE_STMT
            };
            let m = p.start();
            p.bump();
            m.complete(p, kind);
        }
        SyntaxKind::KW_FUNCTION => parse_function(p),
        SyntaxKind::NAME if decls::is_async_before_function(p, 0) => parse_function(p),
        SyntaxKind::KW_MUT => {
            if !parse_foreign_stmt(p, list) {
                decl::parse_value_decl(p);
            }
        }
        SyntaxKind::AT if markup::at_catch_in_code(p) => markup::parse_catch_in_code(p),
        SyntaxKind::AT => {
            // Attributed nested declaration (`@allow(...) function ...` or
            // `@allow(...) Type x = ...`).
            let m = p.start();
            while p.at(SyntaxKind::AT) {
                decls::parse_attribute(p);
            }
            decls::refuse_async_before_function(p);
            if p.at(SyntaxKind::KW_FUNCTION) {
                decls::parse_function_decl_body(p);
                m.complete(p, SyntaxKind::FUNCTION_DECL);
            } else if misplaced::at_top_level_item(p, StmtList::Code) {
                misplaced::parse_top_level_item(p);
                m.complete(p, SyntaxKind::ERROR);
            } else if let Some(kind) = parse_foreign_declaration(p, ValueSite::Body) {
                m.complete(p, kind);
            } else {
                decl::parse_value_decl_inner(p, decl::ValueSite::Body);
                m.complete(p, SyntaxKind::VALUE_DECL);
            }
        }
        _ => return false,
    }
    true
}

/// A function in a body, with the `async` that another language writes before it.
fn parse_function(p: &mut Parser<'_>) {
    let m = p.start();
    decls::refuse_async_before_function(p);
    decls::parse_function_decl_body(p);
    m.complete(p, SyntaxKind::FUNCTION_DECL);
}

/// A statement that starts with a contextual keyword: which one stands at the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ContextualStmt {
    Head,
    Style,
    /// `derived`, `source`, `url mut` or `local mut`: a value declaration's modifier.
    Value,
    Ref,
    Mount,
    Effect,
    AfterResponse,
    Assert,
    Provide,
    Mock,
}

/// The statement a contextual keyword at the cursor starts, if it starts one there.
pub(super) fn contextual_stmt_at(p: &mut Parser<'_>) -> Option<ContextualStmt> {
    if !p.at(SyntaxKind::NAME) {
        return None;
    }
    let same_line = !p.nth_break_before(1);
    let stmt = match p.current_text() {
        "head" if p.nth(1) == SyntaxKind::L_BRACE => ContextualStmt::Head,
        "style" if p.nth(1) == SyntaxKind::L_BRACE => ContextualStmt::Style,
        "derived" | "source" if same_line && at_declared_type(p, 1) => ContextualStmt::Value,
        "url" | "local" if same_line && p.nth(1) == SyntaxKind::KW_MUT => ContextualStmt::Value,
        "ref" if same_line && at_type_or_void(p, 1) => ContextualStmt::Ref,
        "mount" if same_line && at_type_or_void(p, 1) => ContextualStmt::Mount,
        "effect" if p.nth(1) == SyntaxKind::L_BRACE => ContextualStmt::Effect,
        "after" if p.nth_is_contextual_kw(1, "response") && p.nth(2) == SyntaxKind::L_BRACE => {
            ContextualStmt::AfterResponse
        }
        // Keywords only at the start of a test's statements (Language specification →
        // Statements → Statements in a test).
        "assert" if p.test_stmts() => ContextualStmt::Assert,
        "provide" if p.test_stmts() => ContextualStmt::Provide,
        "mock" if p.test_stmts() => ContextualStmt::Mock,
        _ => return None,
    };
    Some(stmt)
}

/// Whether the type of a declaration stands at lookahead token `n`, after `derived`, `mount` or
/// the like. Each of those words is a name elsewhere, so `mount(Pro)` calls a function: only a name
/// right after the `)`, on its line, makes a type of what's in parentheses.
fn at_declared_type(p: &mut Parser<'_>, n: usize) -> bool {
    foreign_type::end_of_type(p, n).is_some_and(|name| {
        p.nth(n) != SyntaxKind::L_PAREN
            || (p.nth(name) == SyntaxKind::NAME && !p.nth_break_before(name))
    })
}

/// [`at_declared_type`], or `void` where a name's type goes.
fn at_type_or_void(p: &mut Parser<'_>, n: usize) -> bool {
    at_declared_type(p, n) || void_value::is_before_name(p, n)
}

/// Statements that start with a contextual keyword.
fn parse_contextual_stmt(p: &mut Parser<'_>) -> bool {
    let Some(stmt) = contextual_stmt_at(p) else {
        return false;
    };
    match stmt {
        ContextualStmt::Head => body_blocks::parse_head_block(p),
        ContextualStmt::Style => body_blocks::parse_style_block(p),
        ContextualStmt::Value => decl::parse_value_decl(p),
        ContextualStmt::Ref => decl::parse_ref_decl(p),
        ContextualStmt::Mount => decl::parse_mount_decl(p),
        ContextualStmt::Effect => decl::parse_effect_decl(p),
        ContextualStmt::AfterResponse => {
            let m = p.start();
            p.bump(); // `after`
            p.bump(); // `response`
            parse_block(p);
            m.complete(p, SyntaxKind::AFTER_RESPONSE_STMT);
        }
        ContextualStmt::Assert => parse_keyword_value_stmt(p, SyntaxKind::ASSERT_STMT),
        ContextualStmt::Provide => parse_keyword_value_stmt(p, SyntaxKind::PROVIDE_STMT),
        ContextualStmt::Mock => decl::parse_mock_stmt(p),
    }
    true
}

/// `assert value` or `provide value`: the keyword, then the value it requires.
fn parse_keyword_value_stmt(p: &mut Parser<'_>, kind: SyntaxKind) {
    let m = p.start();
    let keyword = p.current_text();
    p.bump();
    expr::expect_expr_after(p, keyword);
    m.complete(p, kind);
}

/// An expression statement, or an assignment (`target op= value`).
fn parse_expr_or_assign_stmt(p: &mut Parser<'_>) {
    let m = p.start();
    let lhs = expr::parse_expr(p);
    if lhs.is_some() && expr::at_assign_op(p, 0) && !p.statement_ends_at_line_break(false) {
        let op_text = expr::bump_assign_op(p);
        decl::parse_stmt_value(p, op_text);
        m.complete(p, SyntaxKind::ASSIGN_STMT);
    } else {
        // Nothing that starts a value took no token: the list reports what stands here.
        m.complete_unless_empty(p, SyntaxKind::EXPR_STMT);
    }
}

/// `Upper<` at a statement's start always opens type arguments (Compiler → 10. The front end → The
/// parser → Where the grammar alone can't choose). A record literal (`Box<number> { … }`) and a
/// call (`make<Todo>(…)`) start with type arguments too, so they stay expressions.
pub(crate) fn is_upper_type_args_stmt_start(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return false;
    }
    let is_upper = p
        .current_text()
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_uppercase);
    if !is_upper || p.nth(1) != SyntaxKind::LT || p.nth_break_before(1) {
        return false;
    }
    // A closing tag, which no type starts with.
    if p.nth(2) == SyntaxKind::SLASH && p.nth_is_contiguous_with_prev(2) {
        return false;
    }
    if let Some(after_ty) = p.scan_type_lookahead(0)
        && matches!(p.nth(after_ty), SyntaxKind::L_BRACE | SyntaxKind::L_PAREN)
        && !p.nth_break_before(after_ty)
    {
        return false;
    }
    true
}
