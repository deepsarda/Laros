//! A `store`'s members: values and functions, one per line (Language specification →
//! Declarations → Stores).
//!
//! Every other statement is one error. It's still read, so a name it declares is known where the store
//! uses it.

use laros_diagnostics::messages::S118;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::attributes::token_after_attributes;
use crate::parser::decls::constants::parse_misnamed;
use crate::parser::decls::lists::Lines;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::words_before::refuse_words_in_front;
use crate::parser::stmt::{self, StmtList, ValueSite};

pub(super) fn parse_members(p: &mut Parser<'_>) {
    let mut lines = Lines::default();
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        // A placeholder stands for a statement here, as in a block.
        if p.at(SyntaxKind::SEMI) && lines.between_items(p) {
            continue;
        }
        // A `,` at a line's end, as between the fields of an object.
        if p.at(SyntaxKind::COMMA) && p.nth_break_before(1) {
            p.skip_extra_commas();
            lines.skipped();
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
        refuse_words_in_front(p);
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
            lines.finish(p, item);
            continue;
        };
        member.abandon(p);
        if at_member(p) {
            let from = p.checkpoint();
            let is_function = p.at(SyntaxKind::KW_FUNCTION)
                || token_after_attributes(p)
                    .is_some_and(|token| token.kind == SyntaxKind::KW_FUNCTION);
            stmt::parse_stmt(p, StmtList::Code);
            lines.finish(p, item);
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
    if stmt::at_top_level_item(p, StmtList::Code) {
        stmt::parse_top_level_item(p);
        return;
    }
    // One at a header with no `{` has the header's error.
    let said = p.said_at_cursor();
    let from = p.checkpoint();
    let word = p.current_range();
    let is_effect = matches!(p.current_text(), "ref" | "mount" | "effect");
    let is_tag = p.at_tag_start() || p.at_any_closing_tag();
    let err = p.start();
    if stmt::at_stmt_start(p) {
        stmt::parse_stmt(p, StmtList::Code);
    }
    if !p.consumed_since(from) {
        p.skip_construct(); // no statement takes it, like a closing tag
    }
    p.skip_rest_of_line();
    if let Some(line) = p.span_since(from) {
        if said {
            p.cover(line);
        } else if is_effect {
            p.repeat_errors_since(from);
            let word_quoted = p.quote(word);
            p.error_at(S118::Effect { word: word_quoted }, word);
        } else if is_tag {
            p.error_over(S118::Tag {}, line);
        } else {
            p.error_over(S118::ToDo {}, line);
        }
    }
    err.complete(p, SyntaxKind::ERROR);
}
