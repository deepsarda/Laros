//! A file's setup statements: a call into a package, with more calls chained onto it or not, or the
//! setting of a field of a package's object (Language specification → Declarations → The order of parts; Language
//! specification → Modules → Imports):
//!
//! ```text
//! SetupStatement = Target ( Call { { "." identifier | "[" Expression "]" } Call } | "=" Expression ) .
//! Target         = identifier { "." identifier | "[" Expression "]" } .
//! ```
//!
//! Nothing else stands at a file's top level (Language specification → Modules → Imports): a line
//! that starts with a name and isn't a declaration or a setup statement is one error over the whole
//! line, never a value nothing uses.

use laros_diagnostics::{Arg, NoteId, messages::S072};

use crate::SyntaxKind;
use crate::parser::decls::words_before::words_before_value_of_a_body;
use crate::parser::foreign::refuse_colon_of_assignment;
use crate::parser::{Marker, Parser, expr, note, stmt};

/// Parses a setup statement into `m`, the file item's open node, at its target's first
/// name. Returns the item's kind: `SETUP_STMT`, or `ERROR` for a line that doesn't follow
/// the grammar.
pub(super) fn parse_setup_stmt(p: &mut Parser<'_>, m: Marker) -> SyntaxKind {
    let start = p.checkpoint();
    let instead = what_to_do_instead(p);
    let mut chain = expr::parse_path_expr(p);
    // Whether the chain has a call, and whether it ends in one.
    let mut calls = false;
    let mut ends_in_call = false;
    // Whether a `.` has no name after it, or a `[` isn't closed: that's the line's one error.
    let mut broke_off = false;
    loop {
        match p.current() {
            SyntaxKind::DOT => {
                let before = p.checkpoint();
                chain = expr::parse_field_suffix(p, chain);
                broke_off |= p.found_mistake_since(before);
            }
            SyntaxKind::L_BRACKET if !p.current_break_before() => {
                chain = expr::parse_index_suffix(p, chain);
                broke_off |= p
                    .last_token_range()
                    .is_none_or(|last| &p.text()[last] != "]");
            }
            SyntaxKind::L_PAREN if !p.current_break_before() => {
                let call = chain.precede(p);
                expr::parse_arg_list(p);
                chain = call.complete(p, SyntaxKind::CALL_EXPR);
                (calls, ends_in_call) = (true, true);
                continue;
            }
            _ => break,
        }
        ends_in_call = false;
    }

    if ends_in_call && at_item_end(p) {
        m.complete(p, SyntaxKind::SETUP_STMT);
        return SyntaxKind::SETUP_STMT;
    }
    if !calls {
        refuse_colon_of_assignment(p);
    }
    if !calls && p.eat(SyntaxKind::EQ) {
        expr::expect_stmt_value_after(p, "=");
        m.complete(p, SyntaxKind::SETUP_STMT);
        return SyntaxKind::SETUP_STMT;
    }

    // Anything else: a name alone, `+=`, a chain that doesn't end in a call, an operator. A line
    // that goes on with it is the same mistake.
    let err = p.start();
    skip_with_lines_that_go_on(p, Parser::skip_rest_of_line);
    err.complete_unless_empty(p, SyntaxKind::ERROR);
    if !broke_off && let Some(range) = p.span_since(start) {
        p.error_at(
            S072 {
                found: p.quote(range),
                fix: instead,
            },
            range,
        );
    }
    m.complete(p, SyntaxKind::ERROR);
    SyntaxKind::ERROR
}

/// What to do with the code at the cursor, which can't stand at a file's top level. A component and
/// a function hold statements, so one can move there. Anything else is no statement anywhere.
pub(super) fn what_to_do_instead(p: &mut Parser<'_>) -> Arg {
    note(if at_statement(p) {
        NoteId::MoveIntoWhatUsesIt
    } else {
        NoteId::RemoveItOrDeclare
    })
}

/// Whether what stands at the cursor reads as a statement, like `derived number total = a + b`, with
/// the words of other languages before it or not. A name alone on its line, or with a word that's no
/// operator or a `:` after it, is no value: most likely a declaration starts there, whose word isn't
/// Laros's or isn't all typed yet.
fn at_statement(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        let starts_constant = matches!(
            p.current(),
            SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
        );
        return !starts_constant && stmt::at_stmt_start(p);
    }
    let declares = stmt::contextual_stmt_at(p).is_some() || words_before_value_of_a_body(p) > 0;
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

/// Skips what's left of an item, with `skip_rest`, and the lines below that go on with it.
pub(crate) fn skip_with_lines_that_go_on<'a>(p: &mut Parser<'a>, skip_rest: fn(&mut Parser<'a>)) {
    skip_rest(p);
    while p.current_break_before() && p.continues_value_at(0) {
        p.bump_unit();
        skip_rest(p);
    }
}

/// Whether the call ends the item: a line of its own, a `;` or the end of the file follows, or a
/// word that starts another item, which the file's `end` check reports. Anything else (`?`, an
/// operator, on the next line too) uses the call's value, so the line is no setup statement.
fn at_item_end(p: &mut Parser<'_>) -> bool {
    if p.current_break_before() {
        return !p.continues_value_at(0);
    }
    matches!(
        p.current(),
        SyntaxKind::SEMI
            | SyntaxKind::EOF
            | SyntaxKind::NAME
            | SyntaxKind::AT
            | SyntaxKind::KW_IMPORT
            | SyntaxKind::KW_EXPORT
            | SyntaxKind::KW_EXPOSE
            | SyntaxKind::KW_FUNCTION
            | SyntaxKind::KW_MUT
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
    )
}
