//! Statement and block parsers (Compiler → 10. The front end → The parser → Where the grammar alone
//! can't choose).

mod block_below;
mod bodies;
mod body_blocks;
mod borrowed;
mod choice_in_words;
mod comma;
mod contextual;
mod control;
mod decl;
mod foreign_decl;
mod foreign_function;
mod foreign_type;
mod junk;
mod keyword_of_value;
mod leading_minus;
mod loops;
mod misplaced;
mod misread;
mod missing_if;
mod misspelled;
mod parens;
pub(super) mod past_parens;
mod ref_and_mount;
mod return_in_code;
mod returned_choice;
mod returns;
mod several;
mod then;
mod trailing_block;
mod type_args_decl;
mod type_args_start;
mod word_advice;

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S021};

use self::contextual::parse_contextual_stmt;
use self::type_args_start::declares_with_type_args;
use crate::SyntaxKind;
use crate::parser::cursor::MarkupBody;
use crate::parser::foreign::{Stands, refuse_colon_of_statement};
use crate::parser::lines::LineItems;
use crate::parser::{Missing, Nest, Parser, decls, expr, markup};

pub(crate) use bodies::Bodies;
pub(crate) use borrowed::at_else_if_of_value;
pub(super) use borrowed::borrowed_stmt;
pub(super) use contextual::{
    ContextualStmt, at_word_before_type, contextual_stmt_at, contextual_stmt_from,
};
pub(crate) use control::{
    at_unclosed_header_end, eat_stray_at, parse_body_after, parse_condition, parse_if_header,
    stray_at_keyword,
};
pub(super) use decl::starting_value_example;
pub(crate) use decl::{
    ValueSite, at_assignment, at_value_modifier, parse_value_decl_inner, starts_statement_only,
};

pub(crate) use foreign_decl::parse_foreign_declaration;
pub(crate) use foreign_function::{foreign_function_at, parse_foreign_function, parse_method};
pub(crate) use junk::{at_text_line, ends_line, parse_text_line};
pub(crate) use keyword_of_value::{parse_switch_of_value, read_misspelled_keyword_of_value};
pub(crate) use leading_minus::refuse_minus_below;
pub(crate) use loops::{LoopWord, in_loop_from, parse_for_header, parse_for_stmt};
pub(crate) use misplaced::{bump_through_name, skip_brackets, skip_declaration};
pub(crate) use missing_if::WithoutIf;
pub(crate) use misspelled::{
    KeywordPlace, read_misspelled_else, read_misspelled_keyword, read_misspelled_word,
};
pub(crate) use parens::close_of_parens;
pub(super) use return_in_code::{LastReturn, arent_last, in_value, skip_return_before_value};
pub(super) use returns::{EarlyReturn, ReturnsAbove};
pub(crate) use then::{Branch, Then, eat_then};
pub(crate) use type_args_decl::parse_upper_type_args_decl_inner;
pub(super) use type_args_start::ConstantScans;
pub(crate) use type_args_start::is_upper_type_args_stmt_start;
pub(crate) use word_advice::parens_before_block;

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

/// Parses the block of a function, or of what runs like one: `{ stmt* }`.
pub(crate) fn parse_block(p: &mut Parser<'_>) {
    in_function(p, |p| parse_block_inner(p, StmtList::Code));
}

/// Parses the block of an `after response`: `{ stmt* }`. It has no `return` (Language specification →
/// Statements → after response, on a server, rule 3).
fn parse_block_after_response(p: &mut Parser<'_>) {
    let ctx = p.ctx().in_after_response();
    let outside = p.early_returns.len();
    p.with_ctx(ctx, |p| parse_block_inner(p, StmtList::Code));
    // One in it skips lines of the block, and nothing that stands below that.
    p.early_returns.truncate(outside);
}

/// Runs `read`, which reads the code of a function or of what runs like one, a lambda, an `effect` or
/// a timer: a `return` in it leaves that, whatever stands around it.
pub(crate) fn in_function<R>(p: &mut Parser<'_>, read: impl FnOnce(&mut Parser<'_>) -> R) -> R {
    let ctx = p.ctx().in_function();
    p.with_ctx(ctx, read)
}

/// Runs `read`, which reads the block of a `while`, or of another language's word for one.
fn in_while<R>(p: &mut Parser<'_>, read: impl FnOnce(&mut Parser<'_>) -> R) -> R {
    let ctx = p.ctx().in_while();
    p.with_ctx(ctx, read)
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

/// Parses a block whose statements show markup: `{ stmt* }`.
pub(crate) fn parse_ui_body(p: &mut Parser<'_>) {
    parse_block_inner(p, StmtList::UiBody);
}

/// Parses the body of `what`, a component, a page or a layout: `{ head? stmt* style? }`.
pub(crate) fn parse_body_of(p: &mut Parser<'_>, what: NoteId) {
    let ctx = p.ctx().in_markup_body(MarkupBody::Of(what));
    p.with_ctx(ctx, parse_ui_body);
}

/// The statements of [`parse_body_of`] up to its `}`, where the `{` before them is missing.
pub(crate) fn parse_stmts_of_body(p: &mut Parser<'_>, what: NoteId) {
    let ctx = p.ctx().in_markup_body(MarkupBody::Of(what));
    p.with_ctx(ctx, |p| {
        parse_stmt_list(p, SyntaxKind::R_BRACE, StmtList::UiBody);
    });
}

/// The one statement at the cursor that stands for the body of `what`, with no braces around it.
pub(crate) fn parse_stmt_of_body(p: &mut Parser<'_>, what: NoteId) {
    let ctx = p.ctx().in_markup_body(MarkupBody::Of(what));
    p.with_ctx(ctx, |p| parse_stmt(p, StmtList::UiBody));
}

/// [`parse_body_of`] for a component written as in React, whose `return` before its markup is part
/// of the error that its header has.
pub(crate) fn parse_react_body(p: &mut Parser<'_>) {
    let ctx = p.ctx().in_markup_body(MarkupBody::AsInReact);
    p.with_ctx(ctx, parse_ui_body);
}

fn parse_block_inner(p: &mut Parser<'_>, list: StmtList) {
    if !p.at(SyntaxKind::L_BRACE) {
        p.error_expected(Missing::Sign("{"));
        return;
    }
    p.nested_node(Nest::Block, |p| {
        let m = p.start();
        let open = p.current_range();
        p.bump(); // `{`
        p.last_token_can_end_stmt = false;

        parse_stmt_list(p, SyntaxKind::R_BRACE, list);
        close_block(p, open);
        m.complete(p, SyntaxKind::BLOCK)
    });
}

/// Eats the `}` of the block opened at `open`, or reports the block as never closed.
pub(crate) fn close_block(p: &mut Parser<'_>, open: TextRange) {
    let close_offset = p.current_token_start();
    if p.at(SyntaxKind::R_BRACE) {
        p.note_close(usize::from(open.start()), close_offset);
        p.bump();
    } else if markup::eat_svelte_close(p) {
        p.note_close(usize::from(open.start()), close_offset);
    } else {
        p.report_unclosed(S021::Brace {}, open);
    }
}

/// Statements up to `end_tok`: a block's, an `@{ }`'s, or a snippet's.
pub(crate) fn parse_stmt_list(p: &mut Parser<'_>, end_tok: SyntaxKind, list: StmtList) {
    let returns = ReturnsAbove::in_list(p, list);
    parse_stmts_after(p, end_tok, list, LineItems::default(), returns);
}

/// The rest of a list of statements, up to `end_tok`, after the ones that `lines` has checked and
/// `returns` has read: the first statement of braces that may be a map is read before it's known to be
/// one.
pub(super) fn parse_stmts_after(
    p: &mut Parser<'_>,
    end_tok: SyntaxKind,
    list: StmtList,
    mut lines: LineItems,
    returns: ReturnsAbove,
) {
    // A statement takes the `;` after it. After anything else, a `;` here ends that.
    let mut semi_ends_item = false;
    let mut last_start = p.current_token_start();
    while !p.at(end_tok) && !p.at(SyntaxKind::EOF) && !markup::at_svelte_close(p) {
        if markup::eat_svelte_else(p) {
            lines.separated();
            semi_ends_item = true;
            continue;
        }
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
                lines.skip_extra_semis(p);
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

        if trailing_block::parse_trailing_block(p, lines.after_clean_item()) {
            lines.separated();
            semi_ends_item = true;
            continue;
        }

        // It's still a statement of its own, so its names resolve.
        leading_minus::report_leading_minus(p);

        if !at_stmt_start(p) {
            let before = lines.after_clean_item().then_some(last_start);
            junk::skip_junk_run(p, end_tok, before);
            lines.separated();
            semi_ends_item = true;
            continue;
        }
        let goes_on_line = !p.current_break_before() && p.last_token_can_end_stmt;
        let element = p.at(SyntaxKind::LT);
        last_start = p.current_token_start();
        let before = p.checkpoint();
        let item = lines.start(p);
        if goes_on_line && junk::at_leftover_words(p) {
            junk::skip_leftover_words(p);
        } else {
            returns.read_stmt(p);
        }
        if p.at_swallowed_brace() {
            // `save("x) {`: no statement took the block, so it's a part of the string's mistake.
            let block = p.start();
            parse_block_inner(p, list.of_branch());
            block.complete(p, SyntaxKind::ERROR);
        }
        let read = p.span_since(before);
        lines.finish(p, item);
        semi_ends_item = false;

        if list == StmtList::UiBody
            && element
            && p.last_token_can_end_stmt
            && !p.current_break_before()
            && junk::at_text_after_element(p)
        {
            junk::parse_text_after_element(p, read);
            lines.separated();
            semi_ends_item = true;
        }

        // Every iteration makes progress, even where a statement start took nothing.
        if !p.consumed_since(before) && !p.at(SyntaxKind::EOF) {
            junk::skip_junk_run(p, end_tok, None);
            lines.separated();
            semi_ends_item = true;
        }
    }
}

/// Whether a statement can start at the cursor: a value, a declaration's type, or a word or
/// `@` that starts one.
pub(crate) fn at_stmt_start(p: &mut Parser<'_>) -> bool {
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
    read_first_word(p, list);
    if return_in_code::parse_refused_return(p, list) {
        return;
    }
    if list == StmtList::Insertion && is_if_start(p) {
        parse_expr_or_assign_stmt(p, list);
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
    if list == StmtList::UiBody
        && (junk::at_address(p) || (junk::at_text_line(p) && !several::at_type_of_file(p)))
    {
        junk::parse_text_line(p);
        return;
    }
    // `new Foo(1)` and `a and b` look like a type or a word before a name.
    if expr::at_foreign_word(p) {
        parse_expr_or_assign_stmt(p, list);
        return;
    }
    // Statement starting with `Type lowercase_name` -> ValueDecl. An uppercase name
    // followed by `<` opens type arguments here (Language specification → Markup → Modes →
    // Where a tag can start; Compiler → 10. The front end → The parser → Where the grammar alone
    // can't choose), except in an insertion's value.
    if p.is_type_then_value_ident()
        || decl::at_type_with_no_name(p)
        || decl::at_misnamed_constant(p)
    {
        decl::parse_value_decl(p);
    } else if is_upper_type_args_stmt_start(p)
        && (list != StmtList::Insertion || declares_with_type_args(p))
    {
        type_args_decl::parse_upper_type_args_stmt(p);
    } else if junk::at_apostrophe(p) {
        junk::skip_words_with_apostrophe(p);
    } else if junk::at_word_before_value(p, list) {
        junk::skip_word(p);
    } else {
        parse_expr_or_assign_stmt(p, list);
    }
}

/// Reads the word that starts a statement of `list` as the keyword it's meant to be, and skips an `@`
/// that stands before one of another language.
fn read_first_word(p: &mut Parser<'_>, list: StmtList) {
    read_misspelled_keyword(p, KeywordPlace::Statement(list));
    misspelled::read_misspelled_at_keyword(p);
    borrowed::skip_at_before_word(p);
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
        SyntaxKind::KW_FOR => loops::parse_for_stmt_in(p, list.of_branch()),
        SyntaxKind::KW_MATCH => {
            let m = p.start();
            eat_stray_at(p);
            expr::parse_match_stmt(p, list);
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
        SyntaxKind::NAME if at_words_in_front(p, list) => {
            decls::refuse_words_in_front(p);
            parse_stmt(p, list);
        }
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
            let mut attribute = p.current_range();
            while p.at(SyntaxKind::AT) {
                attribute = p.current_range().cover(p.nth_range(1));
                decls::parse_attribute(p);
            }
            decls::refuse_words_in_front(p);
            if p.at(SyntaxKind::KW_FUNCTION) {
                decls::parse_function_decl_body(p);
                m.complete(p, SyntaxKind::FUNCTION_DECL);
            } else if misplaced::at_top_level_item(p, StmtList::Code) {
                misplaced::parse_top_level_item(p);
                m.complete(p, SyntaxKind::ERROR);
            } else if let Some(kind) = parse_foreign_declaration(p, ValueSite::Body) {
                m.complete(p, kind);
            } else {
                if p.at(SyntaxKind::L_BRACE) && !p.current_break_before() {
                    // `@atch (e) { … }`: nothing with an attribute starts with a block.
                    p.error_leftover_before_cursor(attribute);
                }
                let kind = decl::parse_value_decl_inner(p, decl::ValueSite::Body);
                m.complete(p, kind);
            }
        }
        _ => return false,
    }
    true
}

/// Whether words of other languages stand at the cursor in front of a declaration. Where a line of words is
/// text, a name behind them may be one more of its words: `private store hours`.
fn at_words_in_front(p: &mut Parser<'_>, list: StmtList) -> bool {
    let count = decls::words_in_front(p, 0);
    let may_be_text = list == StmtList::UiBody && p.nth(count) == SyntaxKind::NAME;
    count > 0 && !(may_be_text && junk::at_text_line(p))
}

/// A function in a body.
fn parse_function(p: &mut Parser<'_>) {
    let m = p.start();
    decls::parse_function_decl_body(p);
    m.complete(p, SyntaxKind::FUNCTION_DECL);
}

/// `assert value` or `provide value`: the keyword, then the value it requires.
fn parse_keyword_value_stmt(p: &mut Parser<'_>, kind: SyntaxKind) {
    let m = p.start();
    let keyword = p.current_text();
    p.bump();
    let ctx = if kind == SyntaxKind::ASSERT_STMT {
        p.ctx().condition(p.nest.len())
    } else {
        p.ctx()
    };
    p.with_ctx(ctx, |p| expr::expect_stmt_value_after(p, keyword));
    m.complete(p, kind);
}

/// An expression statement of a `list`, or an assignment (`target op= value`).
fn parse_expr_or_assign_stmt(p: &mut Parser<'_>, list: StmtList) {
    let stands = Stands::here(p, list);
    let m = p.start();
    let lhs = expr::parse_expr_or_target(p);
    if let Some(lhs) = lhs {
        refuse_colon_of_statement(p, stands);
        if stands == Stands::InAnInsertion {
            expr::read_past_unequal_in_insertion(p, lhs);
        }
    }
    if lhs.is_some() && expr::at_assign_op(p, 0) && !p.statement_ends_at_line_break(false) {
        let op = expr::bump_assign_op(p);
        decl::parse_stmt_value(p, op.text);
        m.complete(p, SyntaxKind::ASSIGN_STMT);
    } else {
        // Nothing that starts a value took no token: the list reports what stands here.
        m.complete_unless_empty(p, SyntaxKind::EXPR_STMT);
    }
}
