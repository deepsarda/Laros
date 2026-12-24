//! A `store`'s members: values and functions, one per line (Language specification →
//! Declarations → Stores).
//!
//! Every other statement is one error over it. It's still read, so a name it declares is known
//! where the store uses it.

use laros_base::TextRange;
use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::parser::decls::attributes::token_after_attributes;
use crate::parser::decls::constants::parse_misnamed;
use crate::parser::decls::dispatch;
use crate::parser::decls::lists::Lines;
use crate::parser::decls::refused::bump_through_names;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::words_before::{refuse_words_before_function, words_before_declaration};
use crate::parser::lines::first_line_of;
use crate::parser::stmt::{self, StmtList, ValueSite};
use crate::parser::{Parser, note};

pub(super) fn parse_members(p: &mut Parser<'_>) {
    let mut lines = Lines::of(NoteId::AValueOrFunction);
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        // A placeholder stands for a statement here, as in a block.
        if p.at(SyntaxKind::SEMI) && lines.between_items(p, NoteId::AnotherDeclaration) {
            continue;
        }
        if p.at_stray_close().is_some() {
            let err = p.start();
            p.report_stray_close();
            p.bump();
            err.complete(p, SyntaxKind::ERROR);
            lines.skipped();
            continue;
        }
        if p.at_enclosing_close_bracket() {
            break;
        }
        // One of another language, like `let x = 3` or `x: number = 3`, is a value whose form is
        // the mistake, not its place, and so is one whose name can't be a value's.
        let item = lines.start(p);
        stmt::read_misspelled_keyword(p, stmt::KeywordPlace::Declaration);
        // Before a value is looked for, whose type `protected` could be: `protected static final
        // function void g() { … }`.
        refuse_words_before_function(p);
        let member = p.start();
        let unread = if let Some(kind) = stmt::parse_foreign_declaration(p, ValueSite::Body) {
            member.complete(p, kind);
            None
        } else if at_member(p) {
            Some(member)
        } else {
            parse_misnamed(p, member, ValueSite::Body).err()
        };
        let Some(member) = unread else {
            lines.finish(p, item, NoteId::AnotherDeclaration);
            continue;
        };
        member.abandon(p);
        if at_member(p) {
            let from = p.checkpoint();
            let is_function = p.at(SyntaxKind::KW_FUNCTION)
                || token_after_attributes(p)
                    .is_some_and(|token| token.kind == SyntaxKind::KW_FUNCTION);
            stmt::parse_stmt(p, StmtList::Code);
            lines.finish(p, item, NoteId::AnotherDeclaration);
            if !is_function && stmt::refuse_minus_below(p, Parser::skip_rest_of_line) {
                lines.skipped();
            }
            if p.consumed_since(from) {
                continue;
            }
        }
        parse_other_line(p);
        lines.skipped();
    }
}

/// Whether a value or a function starts at the cursor, or its attributes, or a `head` or a `style`
/// block, whose own error says where it stands.
fn at_member(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::KW_FUNCTION | SyntaxKind::PLACEHOLDER
    ) || (p.at(SyntaxKind::AT) && !p.nth(1).is_reserved_keyword())
        || stmt::at_value_modifier(p)
        || p.is_type_then_value_ident()
        || stmt::is_upper_type_args_stmt_start(p)
        || ((p.at_contextual_kw("head") || p.at_contextual_kw("style"))
            && p.nth(1) == SyntaxKind::L_BRACE)
}

/// What a store can't hold, at the cursor: a statement, a declaration, or a line that is none.
fn parse_other_line(p: &mut Parser<'_>) {
    if skip_string_left_open(p) {
        return;
    }
    // One at a header with no `{` has the header's error.
    let said = p.said_at_cursor();
    let from = p.checkpoint();
    let err = p.start();
    let fix = fix_for(p);
    if matches!(
        fix,
        NoteId::MoveOutOfTheStore | NoteId::MoveToTheTopOfTheFile
    ) {
        bump_through_names(p);
    } else if stmt::at_stmt_start(p) {
        // Its place is the mistake, reported below or `said` already: what else is wrong in it
        // shows once it's moved.
        let ctx = p.ctx().quiet();
        p.with_ctx(ctx, |p| stmt::parse_stmt(p, StmtList::Code));
    }
    if !p.consumed_since(from) {
        p.skip_construct(); // no statement takes it, like a closing tag
    }
    p.skip_rest_of_line();
    if let Some(range) = p.span_since(from) {
        if said {
            p.cover(range);
        } else {
            report(p, range, fix);
        }
    }
    err.complete(p, SyntaxKind::ERROR);
}

fn report(p: &mut Parser<'_>, range: TextRange, fix: NoteId) {
    let first_line = first_line_of(p.text(), range);
    p.error_over(Code::S118, range, [p.quote(first_line), note(fix)]);
}

/// Where the line at the cursor belongs instead.
fn fix_for(p: &mut Parser<'_>) -> NoteId {
    let word = words_before_declaration(p);
    if dispatch::is_declaration_at(p, word) {
        return NoteId::MoveOutOfTheStore;
    }
    match p.current() {
        SyntaxKind::KW_IMPORT => NoteId::MoveToTheTopOfTheFile,
        SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE => NoteId::MoveOutOfTheStore,
        SyntaxKind::LT => NoteId::MoveToAComponent,
        SyntaxKind::NAME if matches!(p.current_text(), "ref" | "mount" | "effect") => {
            NoteId::StoreHasNoMarkup
        }
        _ => NoteId::MoveToAStoreFunction,
    }
}
