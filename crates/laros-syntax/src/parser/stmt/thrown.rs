//! Another language's `throw e`, which is a `return Err(e)` in Laros (Language specification →
//! Statements → Statements of other languages).
//!
//! As for [a word with a header](Parser::leave_header_to_word), its error either writes all of the value
//! as Laros does, or it shows a `…`, and then what's wrong with the value has an error of its own. **An
//! object that's made to be thrown is the exception**: `new Error("a")` belongs to the `throw`, as Laros
//! throws none, so the one error stands for both.

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId, messages::S159};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::expr::{self, code_ahead, is_name_of_file, shown_on_its_line, write_instead};
use crate::parser::lines::report_missing_end;
use crate::parser::parts::end_of_value;
use crate::replaced_globals::replaced_js_global;

/// Parses the `throw` at the cursor and the value behind it, with the one error at the word.
pub(super) fn parse_throw(p: &mut Parser<'_>) {
    let m = p.start();
    let start = p.nth_range(1).start();
    let first = code_at(p, start.into());
    let thrown = end_of_value(p, first);
    let value = range_usize(first.start, thrown.last);
    let is_of_throw = is_made_to_be_thrown(p, value);
    let has_more = thrown.next.kind == SyntaxKind::COMMA;
    let laros = value_in_laros(p, value).filter(|_| !is_of_throw && !has_more);
    let line = format!("return Err({})", laros.as_deref().unwrap_or("…"));
    let word = Arg::Text(p.current_text().into());
    p.error_here(S159 {
        word,
        fix: write_instead(&line),
    });
    let err = p.start();
    p.bump(); // `throw`
    err.complete(p, SyntaxKind::ERROR);
    if laros.is_some() {
        // It may go on over lines: `a⏎.b()`.
        while !p.at(SyntaxKind::EOF) && p.current_token_start() < thrown.last {
            p.skip_construct();
        }
    } else if is_of_throw {
        p.skip_rest_of_line();
    } else {
        parse_wrong_value(p, value);
    }
    m.complete(p, SyntaxKind::ERROR);
}

/// Reads the `value` at the cursor, which the advice doesn't show, with an error for what's wrong with
/// it. Where a value reads right, that's what stands behind it: the `b` of `throw a b`. A `,` there gets
/// its error from the list of statements, as behind any other one.
fn parse_wrong_value(p: &mut Parser<'_>, value: TextRange) {
    let from = p.checkpoint();
    let _ = expr::parse_expr(p);
    if p.found_mistake_since(from) {
        p.skip_rest_of_line();
    } else if !p.at_line_item_end() && !p.at(SyntaxKind::COMMA) {
        let first = p.current_range();
        let behind = TextRange::new(first.start(), value.end().max(first.end()));
        report_missing_end(p, first, behind, NoteId::AnotherStatement);
        p.skip_rest_of_line();
    }
}

/// Whether the `value` is an object that another language makes to throw it: behind a `new`, or a call of
/// a class that Laros has none of, `Error("a")`.
fn is_made_to_be_thrown(p: &Parser<'_>, value: TextRange) -> bool {
    let first = code_at(p, value.start().into());
    let name = &p.text()[first.start..first.end];
    let next = code_at(p, first.end);
    let is_new = name == "new" && next.kind == SyntaxKind::NAME && !next.break_before;
    let is_call = next.kind == SyntaxKind::L_PAREN && !next.break_before;
    is_new || (is_call && replaced_js_global(name, None).is_some() && !is_name_of_file(p, name))
}

/// The code at `value`, as Laros writes it. `None` where it has a mistake that it would still have in the
/// advice, also one that only a name shows, like JavaScript's `JSON`.
fn value_in_laros(p: &Parser<'_>, value: TextRange) -> Option<String> {
    let code = shown_on_its_line(&code_ahead(p, value)?)?;
    let first = code.split(|c: char| !c.is_ascii_alphanumeric()).next()?;
    let is_replaced = replaced_js_global(first, None).is_some() && !is_name_of_file(p, first);
    (!is_replaced && p.kind_of_inserted(&code).is_some()).then_some(code)
}
