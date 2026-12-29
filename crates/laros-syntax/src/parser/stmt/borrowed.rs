//! Statements of other languages that Laros writes another way: `elif`, `switch`, `try`, `throw`
//! and the like. Each is one error at its word, which its row in the table of words says, and the blocks
//! it holds are still read, so what's in them is known.
//!
//! A misspelling of one, like `swich (a) { … }`, has the same error (Language specification →
//! Statements → Statements of other languages). A person's own name may be a letter away from one
//! too, so it's a misspelling only with parentheses and a block after it, as no name has them.

use laros_diagnostics::words::{self, Place, ReadAs};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{code_at, end_on_line, ends_with_value};
use crate::parser::expr::{self, read_matched_value, start_with_statement};
use crate::parser::parts::{self, Names};
use crate::parser::stmt::block_below::has_block;
use crate::parser::stmt::loops::parse_for_stmt_in;
use crate::parser::stmt::parens::{after_parens, is_word};
use crate::parser::stmt::past_parens::are_around_a_part;
use crate::parser::stmt::{StmtList, control, in_while, misplaced, misspelled, parse_block_inner};

/// What the statement is read as that starts with `word` in another language, if one does. A word that
/// only stands before a declaration starts none, and `assert`, `mock` and `provide` are Laros's own.
pub(super) fn borrowed_stmt(word: &str) -> Option<ReadAs> {
    let read_as = words::row(word, Place::Statement)?.row().read_as;
    let starts_none =
        matches!(read_as, ReadAs::Word | ReadAs::Declaration) || misspelled::is_keyword(word);
    (!starts_none).then_some(read_as)
}

/// Whether parentheses and a block follow the word of a statement that's read like that.
const fn takes_header_and_block(read_as: ReadAs) -> bool {
    matches!(
        read_as,
        ReadAs::If | ReadAs::ElseIf | ReadAs::While | ReadAs::For | ReadAs::Match
    )
}

/// The word of the table at the cursor, or the one that's misspelled there, and what its statement is
/// read as.
fn word_at<'a>(p: &mut Parser<'a>) -> Option<(&'a str, ReadAs)> {
    if !matches!(p.current(), SyntaxKind::NAME | SyntaxKind::KW_SWITCH) {
        return None;
    }
    let written = p.current_text();
    if let Some(read_as) = borrowed_stmt(written) {
        return Some((written, read_as));
    }
    if !has_block(p, 0) {
        return None;
    }
    let with_header = words::all()
        .map(|(_, row)| row)
        .filter(|row| row.place == Place::Statement && takes_header_and_block(row.read_as))
        .flat_map(|row| row.words.iter().copied());
    // `batch`, `patch` and `watch` are words of their own.
    let catch = written.starts_with(['c', 'C']).then_some("catch");
    let word = misspelled::nearest(written, with_header.chain(catch))?;
    Some((word, borrowed_stmt(word)?))
}

/// What the word at the cursor is read as when it starts the statement it does elsewhere: with a
/// block, a header and a block, or a value after it. Otherwise it's a name, which `switch` never is.
fn borrowed_at(p: &mut Parser<'_>) -> Option<ReadAs> {
    let (_, read_as) = word_at(p)?;
    let is_before_block = p.nth(1) == SyntaxKind::L_BRACE;
    let starts = match read_as {
        ReadAs::Match if p.at(SyntaxKind::KW_SWITCH) => true,
        ReadAs::If | ReadAs::ElseIf | ReadAs::While | ReadAs::For | ReadAs::Match => {
            has_block(p, 0) || at_bare_header(p) == Some(SyntaxKind::L_BRACE)
        }
        ReadAs::Block => is_before_block,
        ReadAs::Try => is_before_block || has_block(p, 0),
        ReadAs::Value => {
            !p.nth_break_before(1) && (is_before_block || misspelled::starts_value_after_word(p, 1))
        }
        ReadAs::Word | ReadAs::Declaration => false,
    };
    starts.then_some(read_as)
}

/// Whether a statement of another language starts at the cursor.
pub(super) fn at_borrowed_stmt(p: &mut Parser<'_>) -> bool {
    borrowed_at(p).is_some()
}

/// Whether `( … ) {` follows the word at the cursor, or `( … ):`, as Python writes it.
fn at_header_and_body(p: &mut Parser<'_>) -> bool {
    has_block(p, 0) || after_parens(p, 1).is_some_and(|after| after.kind == SyntaxKind::COLON)
}

/// What ends a header without parentheses after the word at the cursor, on its line: the `{` of its
/// block, or the `:` that Python writes for one. It may start with [those of a
/// part](has_parens_around_a_part). `None` for what's no header, like the name and the `=` of a
/// declaration, or `unless(a) == Todo { done: true }`, which compares what a call gives.
pub(super) fn at_bare_header(p: &mut Parser<'_>) -> Option<SyntaxKind> {
    if p.nth_break_before(1) {
        return None;
    }
    let may_be_call = !misspelled::starts_value_after_word(p, 1);
    if may_be_call && !has_parens_around_a_part(p) {
        return None;
    }
    let start = usize::from(p.nth_range(1).start());
    let end = end_on_line(p, start);
    let next = code_at(p, end);
    if may_be_call && next.kind == SyntaxKind::L_BRACE && !start_with_statement(p, next.start) {
        return None;
    }
    let ends = matches!(next.kind, SyntaxKind::L_BRACE | SyntaxKind::COLON) && !next.break_before;
    (ends && ends_with_value(&p.text()[start..end])).then_some(next.kind)
}

/// Whether the parentheses after the word at the cursor stand around a part of its header alone: of a
/// condition, or a loop's item.
fn has_parens_around_a_part(p: &mut Parser<'_>) -> bool {
    match word_at(p) {
        Some((_, ReadAs::For)) => has_item_in_parens(p),
        _ => are_around_a_part(p, 1),
    }
}

/// Whether the parentheses after the loop's word at the cursor stand around its item alone:
/// `foreach (a) in xs {`.
fn has_item_in_parens(p: &mut Parser<'_>) -> bool {
    after_parens(p, 1).is_some_and(|after| is_word(p, after, "of") || is_word(p, after, "in"))
}

/// Whether another language's `else if`, one word, goes on with the `if` before the cursor. On a
/// line of its own, `elif(a)` with no block is a call.
pub(super) fn at_else_if(p: &mut Parser<'_>) -> bool {
    word_at(p).is_some_and(|(_, read_as)| read_as == ReadAs::ElseIf)
        && (!p.current_break_before() || at_header_and_body(p) || at_bare_header(p).is_some())
}

/// [`at_else_if`] after an `if` that's a value, whose branches may have no braces. On a line of its
/// own, `elif (a) b` is no call: nothing goes on from one like that.
pub(crate) fn at_else_if_of_value(p: &mut Parser<'_>) -> bool {
    at_else_if(p)
        || (borrowed_stmt(p.current_text()) == Some(ReadAs::ElseIf)
            && after_parens(p, 1).is_some_and(|after| misplaced::starts_value(after.kind)))
}

/// Skips the `@` before a word of another language that starts a statement here, or before a
/// `while`: code takes none, whatever follows it. The word has an error of its own.
pub(super) fn skip_at_before_word(p: &mut Parser<'_>) {
    if !p.at(SyntaxKind::AT) || !p.nth_is_contiguous_with_prev(1) || !has_block(p, 1) {
        return;
    }
    let is_while = p.nth(1) == SyntaxKind::KW_WHILE;
    let word = p.nth_text(1);
    let is_borrowed = borrowed_stmt(word).is_some_and(takes_header_and_block);
    if !is_while && !is_borrowed {
        return;
    }
    if is_while {
        let (at, keyword) = (p.current_range(), p.nth_range(1));
        control::report_stray_at(p, at, keyword);
    }
    p.bump_as_error(); // `@`
}

/// The word at the cursor, in an error node with its one error.
pub(super) fn refuse_word(p: &mut Parser<'_>) {
    let Some((word, _)) = word_at(p) else {
        return;
    };
    report(p, word);
    p.bump_as_error();
}

/// Reports the word at the cursor, which is `word` or misspells it.
fn report(p: &mut Parser<'_>, word: &str) {
    let (written, at) = (p.current_text(), p.current_range());
    p.error_of_misspelled_word(written, word, Place::Statement, at);
}

/// Whether the `while (a)` or the `until (a)` that ends a `do { … }` stands at the cursor, after its
/// block. With a block of its own, a `while` is another loop.
fn at_last_test(p: &mut Parser<'_>) -> bool {
    let is_test = if p.at(SyntaxKind::KW_WHILE) {
        true
    } else if !p.at_contextual_kw("until") {
        false
    } else {
        p.nth(1) == SyntaxKind::L_PAREN
            || (!p.current_break_before() && misspelled::starts_value_after_word(p, 1))
    };
    is_test && !has_block(p, 0)
}

/// Reports the `switch` at the cursor, or a misspelling of it. `None` when the word is none.
pub(super) fn report_switch(p: &mut Parser<'_>) -> Option<()> {
    let Some((word, ReadAs::Match)) = word_at(p) else {
        return None;
    };
    report(p, word);
    Some(())
}

/// Parses the statement of another language at the cursor, in a list of kind `list`, if one
/// starts there.
pub(super) fn parse_borrowed_stmt(p: &mut Parser<'_>, list: StmtList) -> bool {
    let Some(read_as) = borrowed_at(p) else {
        return false;
    };
    match read_as {
        ReadAs::If | ReadAs::ElseIf => control::parse_if_stmt(p, list.of_branch()),
        ReadAs::While => control::parse_while_stmt(p),
        ReadAs::For => parse_for_stmt_in(p, list.of_branch()),
        ReadAs::Block => {
            let m = p.start();
            refuse_word(p);
            in_while(p, |p| parse_block_inner(p, StmtList::Code));
            if at_last_test(p) {
                p.bump();
                let _ = control::parse_condition(p, "while");
            }
            m.complete(p, SyntaxKind::ERROR);
        }
        ReadAs::Try => parse_try(p, list),
        // `throw e`, `delete a.b`: what's wrong behind the word is on its line, or a mistake of its own.
        ReadAs::Value => {
            let m = p.start();
            refuse_word(p);
            let _ = expr::parse_expr(p);
            p.skip_rest_of_line();
            m.complete(p, SyntaxKind::ERROR);
        }
        ReadAs::Match => {
            let m = p.start();
            refuse_word(p);
            let _ = p.keyword_paren_header("match", read_matched_value);
            while !matches!(p.current(), SyntaxKind::L_BRACE | SyntaxKind::EOF)
                && !p.current_break_before()
                && !p.at_enclosing_close_bracket()
            {
                p.skip_construct();
            }
            if p.at(SyntaxKind::L_BRACE) {
                misplaced::skip_brackets(p);
            }
            m.complete(p, SyntaxKind::ERROR);
        }
        ReadAs::Word | ReadAs::Declaration => return false,
    }
    true
}

/// `try { … } catch (e) { … } finally { … }`, from its `try`, or from a `catch` with none before it.
fn parse_try(p: &mut Parser<'_>, list: StmtList) {
    let m = p.start();
    let list = list.of_branch();
    refuse_word(p);
    if p.at(SyntaxKind::L_PAREN) {
        parse_after_catch(p, list);
    } else {
        parse_block_inner(p, list);
    }
    while at_catch_or_finally(p) {
        p.bump();
        parse_after_catch(p, list);
    }
    m.complete(p, SyntaxKind::ERROR);
}

/// Whether a `catch` or a `finally` that goes on with a `try` stands at the cursor.
fn at_catch_or_finally(p: &mut Parser<'_>) -> bool {
    let is_word =
        p.at_contextual_kw("finally") || word_at(p).is_some_and(|(word, _)| word == "catch");
    is_word && matches!(p.nth(1), SyntaxKind::L_PAREN | SyntaxKind::L_BRACE)
}

/// What follows a `catch` or a `finally`: the names in its parentheses, where it has some, and the
/// block that knows them. The parentheses go away with the `catch`, so nothing else in them is a mistake.
fn parse_after_catch(p: &mut Parser<'_>, list: StmtList) {
    let scope = p.start();
    if p.at(SyntaxKind::L_PAREN) {
        let header = p.start();
        parts::parse_parts(p, Names::Bare);
        header.complete(p, SyntaxKind::ERROR);
        // A string left open in them, as in `catch ("x) {`, swallowed the block's `{`.
        let _ = p.at_swallowed_brace();
    }
    if p.at(SyntaxKind::L_BRACE) {
        parse_block_inner(p, list);
    }
    scope.complete_unless_empty(p, SyntaxKind::BLOCK);
}
