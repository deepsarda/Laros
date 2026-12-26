//! A line at the top of a file that makes nothing there and sets nothing up. Its one error, `S072`, says
//! where it goes: a statement in a function, a tag in a component, and what only a body holds, like
//! `mut` or `derived`, in the one that uses it.

use laros_base::{FilePath, TextRange};
use laros_diagnostics::words::{self, Place};
use laros_diagnostics::{Message, messages::S072};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::code_at;
use crate::parser::decls::dispatch::at_top_level_recovery;
use crate::parser::decls::names::parse_name_def;
use crate::parser::decls::setup::skip_with_lines_that_go_on;
use crate::parser::decls::strings::at_string;
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt::{self, ContextualStmt, ends_line};
use crate::parser::{Marker, Parser, expr};

/// Whether the code of `file` runs only on a server, which its path tells: a server file, or one in
/// `db/`.
#[must_use]
pub fn runs_on_a_server(file: &FilePath) -> bool {
    let name = file.file_name().to_ascii_lowercase();
    name.ends_with(".server.lr") || file.as_str().starts_with("db/")
}

/// The error for the line at the cursor, which is no item of a file.
pub(super) fn what_stands_here(p: &mut Parser<'_>) -> Message {
    if p.at_tag_start() || p.at_any_closing_tag() {
        S072::Tag {}.into()
    } else if !at_statement(p) {
        S072::Unfinished {}.into()
    } else if runs_on_a_server(p.file()) {
        S072::ToDoOnTheServer {}.into()
    } else {
        S072::ToDo {}.into()
    }
}

/// Skips what other languages have at the top of a file, with the error of its row, and returns whether it stood
/// at the cursor: `"use client"`, a `<script>` with all it holds, or a line like `package todos`.
pub(super) fn refuse_line_of_another_language(p: &mut Parser<'_>) -> bool {
    let at = p.current_range();
    let start = usize::from(at.start());
    let (word, place, end) = if at_string(p, 0) {
        let end = code_at(p, start).end;
        (p.text()[start..end].replace('\'', "\""), Place::Top, end)
    } else if p.at_tag_start() && p.tag_name_at(start + 1) == "script" {
        let tag = p.text()[start..].find('>').map_or(1, |close| close + 1);
        ("<script>".to_owned(), Place::Top, start + tag)
    } else if p.at(SyntaxKind::NAME) && p.nth(1) == SyntaxKind::NAME && !p.nth_break_before(1) {
        (p.text()[at].to_owned(), Place::Import, at.end().into())
    } else {
        return false;
    };
    if words::row(&word, place).is_none() {
        return false;
    }
    p.skip_construct();
    if place == Place::Import {
        p.skip_rest_of_line();
    }
    p.error_of_word(&word, place, range_usize(start, end));
    true
}

/// Whether what stands at the cursor reads as a statement, like `derived number total = a + b`. A name
/// alone on its line, or with a word that's no operator or a `:` after it, is no value: most likely a
/// declaration starts there, whose word isn't Laros's or isn't all typed yet.
fn at_statement(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        let starts_constant = matches!(
            p.current(),
            SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
        );
        return !starts_constant && stmt::at_stmt_start(p);
    }
    let declares = stmt::contextual_stmt_at(p).is_some();
    let next = p.nth(1);
    if declares || next == SyntaxKind::KW_IS || expr::is_infix_word(p, 1) {
        return true;
    }
    let is_alone = p.nth_break_before(1) && !p.continues_value_at(1);
    !(is_alone
        || next.is_reserved_keyword()
        || matches!(
            next,
            SyntaxKind::NAME | SyntaxKind::COLON | SyntaxKind::SEMI | SyntaxKind::EOF
        ))
}

/// Skips the statement at the cursor: its line, and what the brackets on it hold. One left open ends
/// it, so that the declarations below are still read.
pub(super) fn skip_statement(p: &mut Parser<'_>) {
    loop {
        let opens = matches!(
            p.current(),
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE
        );
        let start = p.current_range().start().into();
        if opens && end_of_brackets(p, start).is_none() {
            p.bump_unit();
            return;
        }
        p.skip_construct();
        if p.at_line_item_end() || at_top_level_recovery(p) {
            return;
        }
    }
}

/// Reads what only a body holds, like `mut number count = 0`, into `m`, with one error at its first
/// word unless the item has one already (`said`), and returns the node's kind. The variable's name is
/// known, so what uses it has no error. Gives `m` back when nothing of the kind stands there.
pub(super) fn refuse_part_of_a_body(
    p: &mut Parser<'_>,
    m: Marker,
    said: bool,
) -> Result<SyntaxKind, Marker> {
    let is_mut = p.at(SyntaxKind::KW_MUT);
    if !is_mut && !at_word_of_a_body(p) {
        return Err(m);
    }
    let word = p.current_range();
    p.bump();
    if !is_mut {
        p.eat(SyntaxKind::KW_MUT); // `url mut`
    }
    if said {
        // The word before it has the error.
    } else if is_mut {
        report_mut(p, word);
    } else {
        let message = S072::Derived {
            word: p.quote(word),
        };
        p.error_at(message, word);
    }
    while !p.at_line_item_end() {
        if p.at(SyntaxKind::NAME) && (p.nth(1) == SyntaxKind::EQ || ends_line(p, 1)) {
            parse_name_def(p);
            break;
        }
        p.skip_construct();
    }
    skip_with_lines_that_go_on(p, Parser::skip_rest_of_line);
    m.complete(p, SyntaxKind::ERROR);
    Ok(SyntaxKind::ERROR)
}

/// Whether a word that isn't `mut` starts what a component's body holds, or another one's.
fn at_word_of_a_body(p: &mut Parser<'_>) -> bool {
    use ContextualStmt as C;
    match stmt::contextual_stmt_at(p) {
        Some(C::Value | C::Ref | C::Mount | C::Effect | C::Head | C::Style) => true,
        Some(C::AfterResponse | C::Assert | C::Provide | C::Mock) | None => false,
    }
}

/// Reports the `mut` at `word`, which the cursor stands behind.
fn report_mut(p: &mut Parser<'_>, word: TextRange) {
    let message: Message = if runs_on_a_server(p.file()) {
        S072::VariableThatChangesOnTheServer {}.into()
    } else {
        S072::VariableThatChanges {}.into()
    };
    let with_space = TextRange::new(word.start(), p.current_range().start());
    let is_one_line = p.text()[with_space].trim_end() == "mut" && !p.current_break_before();
    if is_one_line && p.is_type_then_value_ident() {
        p.error_with_unsafe_fix(message, word, with_space, "");
    } else {
        p.error_at(message, word);
    }
}
