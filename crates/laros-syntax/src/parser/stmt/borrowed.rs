//! Statements of other languages that Laros writes another way: `elif`, `switch`, `try`, `throw`
//! and the like. Each is one error at its word, which names what Laros has, and the blocks it
//! holds are still read, so what's in them is known.
//!
//! A misspelling of one, like `swich (a) { … }`, has the same error (Language specification →
//! Statements → Statements of other languages). A person's own name may be a letter away from one
//! too, so it's a misspelling only with parentheses and a block after it, as no name has them.

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::loop_text::{InLaros, LoopStart, advice_for};
use crate::parser::Parser;
use crate::parser::ahead::{code_at, end_on_line};
use crate::parser::expr::write_instead;
use crate::parser::parts::{self, Names};
use crate::parser::stmt::bare_for::at_word_before_list;
use crate::parser::stmt::past_parens::are_around_a_part;
use crate::parser::stmt::{StmtList, control, for_loop, misplaced, misspelled, parse_block_inner};

/// What a statement of another language is read as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReadAs {
    /// An `if`, whose word is another.
    If,
    /// A `while`, whose word is another.
    While,
    /// A `for`, whose word is another.
    For,
    /// `do { … } while (…)`, `loop { … }`: a word and a block.
    Loop,
    /// `try { … } catch (e) { … } finally { … }`.
    Try,
    /// A `catch (e) { … }` with no `try` before it.
    Catch,
    /// `throw value`: nothing of its line stands anywhere else.
    Line,
    /// `switch (value) { case … }`: its braces hold no statements.
    Switch,
}

impl ReadAs {
    /// Whether parentheses and a block follow its word.
    const fn takes_header_and_block(self) -> bool {
        match self {
            Self::If | Self::While | Self::For | Self::Catch | Self::Switch => true,
            Self::Loop | Self::Try | Self::Line => false,
        }
    }
}

/// A word, what Laros writes instead, and what it's read as.
type Word = (&'static str, &'static str, ReadAs);

/// What Laros has in place of a `try` and its `catch`.
const MATCH_ON_RESULT: &str = "match (…) { Ok(value) => …; Err(error) => … }";

/// What Laros has in place of an `else if` in one word.
const ELSE_IF: &str = "else if (…) { … }";

const WORDS: [Word; 12] = [
    ("elif", ELSE_IF, ReadAs::If),
    ("elsif", ELSE_IF, ReadAs::If),
    ("elseif", ELSE_IF, ReadAs::If),
    ("unless", "if (!(…)) { … }", ReadAs::If),
    ("until", "while (!(…)) { … }", ReadAs::While),
    ("foreach", "for (Task task of tasks) { … }", ReadAs::For),
    ("do", "while (…) { … }", ReadAs::Loop),
    ("loop", "while (true) { … }", ReadAs::Loop),
    ("switch", "match (…) { … }", ReadAs::Switch),
    ("try", MATCH_ON_RESULT, ReadAs::Try),
    ("catch", MATCH_ON_RESULT, ReadAs::Catch),
    ("throw", "return Err(…)", ReadAs::Line),
];

/// The word of the table at the cursor, or the one that's misspelled there.
fn word_at(p: &mut Parser<'_>) -> Option<Word> {
    if !p.at(SyntaxKind::NAME) {
        return None;
    }
    let written = p.current_text();
    let of_table = |name: &str| WORDS.into_iter().find(|&(word, ..)| word == name);
    if let Some(word) = of_table(written) {
        return Some(word);
    }
    if !at_header_and_block(p) {
        return None;
    }
    let meant = WORDS
        .into_iter()
        .filter(|(.., read_as)| read_as.takes_header_and_block())
        .map(|(word, ..)| word)
        // `batch`, `patch` and `watch` are words of their own.
        .filter(|&word| word != "catch" || written.starts_with(['c', 'C']));
    misspelled::nearest(written, meant).and_then(of_table)
}

/// Whether another language has a statement that starts with `word`, and Laros has none.
pub(super) fn is_borrowed_word(word: &str) -> bool {
    WORDS.iter().any(|(borrowed, ..)| *borrowed == word)
}

/// What the word at the cursor is read as when it starts the statement it does elsewhere: with a
/// block or a header and a block after it, or, for `throw`, a value on its line. Otherwise it's a
/// name.
fn borrowed_at(p: &mut Parser<'_>) -> Option<ReadAs> {
    let (.., read_as) = word_at(p)?;
    let starts = match read_as {
        ReadAs::Catch => at_header_and_block(p),
        ReadAs::If | ReadAs::While | ReadAs::For | ReadAs::Switch => {
            at_header_and_block(p) || at_bare_header(p) == Some(SyntaxKind::L_BRACE)
        }
        ReadAs::Loop | ReadAs::Try => p.nth(1) == SyntaxKind::L_BRACE,
        ReadAs::Line => {
            !p.nth_break_before(1)
                && matches!(
                    p.nth(1),
                    SyntaxKind::NAME | SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING
                )
        }
    };
    starts.then_some(read_as)
}

/// Whether a statement of another language starts at the cursor.
pub(super) fn at_borrowed_stmt(p: &mut Parser<'_>) -> bool {
    borrowed_at(p).is_some()
}

/// How far a header is read ahead for its `)`: past that, the word is a call's.
const LONGEST_HEADER: usize = 64;

/// Whether `( … ) {` follows the word at the cursor.
fn at_header_and_block(p: &mut Parser<'_>) -> bool {
    parens_then_brace(p, 1)
}

/// Whether `( … ) {` follows the word at the cursor, or `( … ):`, as Python writes it.
fn at_header_and_body(p: &mut Parser<'_>) -> bool {
    after_parens(p, 1)
        .is_some_and(|after| matches!(p.nth(after), SyntaxKind::L_BRACE | SyntaxKind::COLON))
}

/// What ends a header without parentheses after the word at the cursor, on its line: the `{` of its
/// block, or the `:` that Python writes for one. It may start with [those of a
/// part](has_parens_around_a_part). `None` for what's no header, like the name and the `=` of a
/// declaration.
fn at_bare_header(p: &mut Parser<'_>) -> Option<SyntaxKind> {
    if p.nth_break_before(1) {
        return None;
    }
    if !misspelled::starts_value_after_word(p, 1) && !has_parens_around_a_part(p) {
        return None;
    }
    let start = usize::from(p.nth_range(1).start());
    let end = end_on_line(p, start);
    let next = code_at(p, end);
    let ends = matches!(next.kind, SyntaxKind::L_BRACE | SyntaxKind::COLON) && !next.break_before;
    // `loop x = {`: after an operator, the `{` is a value's.
    let ends_value = |c: char| c.is_ascii_alphanumeric() || "_)]\"?".contains(c);
    (ends && p.text()[start..end].ends_with(ends_value)).then_some(next.kind)
}

/// Whether the parentheses after the word at the cursor stand around a part of its header alone: of a
/// condition, or a loop's item.
fn has_parens_around_a_part(p: &mut Parser<'_>) -> bool {
    match word_at(p) {
        Some((.., ReadAs::For)) => has_item_in_parens(p),
        _ => are_around_a_part(p, 1),
    }
}

/// Whether the parentheses after the loop's word at the cursor stand around its item alone:
/// `foreach (a) in xs {`.
fn has_item_in_parens(p: &mut Parser<'_>) -> bool {
    after_parens(p, 1).is_some_and(|after| at_word_before_list(p, after))
}

/// Whether `( … ) {` stands at lookahead token `open`, with the `{` on the `)`'s line.
pub(super) fn parens_then_brace(p: &mut Parser<'_>, open: usize) -> bool {
    after_parens(p, open).is_some_and(|n| p.nth(n) == SyntaxKind::L_BRACE)
}

/// The lookahead token after the parentheses at token `open`, on the `)`'s line.
pub(super) fn after_parens(p: &mut Parser<'_>, open: usize) -> Option<usize> {
    let after = close_of_parens(p, open)? + 1;
    (!p.nth_break_before(after)).then_some(after)
}

/// The lookahead token that closes the parentheses at token `open`.
pub(crate) fn close_of_parens(p: &mut Parser<'_>, open: usize) -> Option<usize> {
    if p.nth(open) != SyntaxKind::L_PAREN {
        return None;
    }
    close_around(p, open + 1)
}

/// The lookahead token that closes the parentheses around token `first`.
pub(super) fn close_around(p: &mut Parser<'_>, first: usize) -> Option<usize> {
    let mut depth = 0usize;
    for n in first..first + LONGEST_HEADER {
        match p.nth(n) {
            SyntaxKind::L_PAREN => depth += 1,
            SyntaxKind::R_PAREN if depth == 0 => return Some(n),
            SyntaxKind::R_PAREN => depth -= 1,
            SyntaxKind::EOF | SyntaxKind::L_BRACE | SyntaxKind::R_BRACE => return None,
            _ => {}
        }
    }
    None
}

/// Whether another language's `else if`, one word, goes on with the `if` before the cursor. On a
/// line of its own, `elif(a)` with no block is a call.
pub(super) fn at_else_if(p: &mut Parser<'_>) -> bool {
    word_at(p).is_some_and(|(word, ..)| matches!(word, "elif" | "elsif" | "elseif"))
        && (!p.current_break_before() || at_header_and_body(p) || at_bare_header(p).is_some())
}

/// [`at_else_if`] after an `if` that's a value, whose branches may have no braces. On a line of its
/// own, `elif (a) b` is no call: nothing goes on from one like that.
pub(crate) fn at_else_if_of_value(p: &mut Parser<'_>) -> bool {
    at_else_if(p)
        || (matches!(p.current_text(), "elif" | "elsif" | "elseif")
            && after_parens(p, 1).is_some_and(|after| misplaced::starts_value(p.nth(after))))
}

/// Skips the `@` before a word of another language that starts a statement here, or before a
/// `while`: code takes none, whatever follows it. The word has an error of its own.
pub(super) fn skip_at_before_word(p: &mut Parser<'_>) {
    if !p.at(SyntaxKind::AT) || !p.nth_is_contiguous_with_prev(1) || !parens_then_brace(p, 2) {
        return;
    }
    let is_while = p.nth(1) == SyntaxKind::KW_WHILE;
    let word = p.nth_text(1);
    let is_borrowed = WORDS
        .iter()
        .any(|&(borrowed, _, read_as)| borrowed == word && read_as.takes_header_and_block())
        && word != "catch";
    if !is_while && !is_borrowed {
        return;
    }
    if is_while {
        let (at, keyword) = (p.current_range(), p.nth_range(1));
        control::report_stray_at(p, at, keyword);
    }
    let err = p.start();
    p.bump(); // `@`
    err.complete(p, SyntaxKind::ERROR);
}

/// The word at the cursor, in an error node with its one error.
pub(super) fn refuse_word(p: &mut Parser<'_>) {
    let Some((_, instead, _)) = word_at(p) else {
        return;
    };
    // An `elif a in xs {` or an `elif (a) in xs {` has no other error to write its condition.
    let own = (instead == ELSE_IF).then(|| bare_condition(p)).flatten();
    let advice = own.map_or_else(
        || write_instead(instead),
        |own| own.write_instead("else if"),
    );
    let err = p.start();
    let word = Arg::Text(p.current_text().into());
    p.error_here(Code::S159, [word, advice]);
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// The condition after the word at the cursor, as Laros writes it, when it has no parentheses around
/// it and its block after it.
fn bare_condition(p: &mut Parser<'_>) -> Option<InLaros> {
    if p.nth(1) == SyntaxKind::L_PAREN && !are_around_a_part(p, 1) {
        return None;
    }
    at_bare_header(p)?;
    let start = usize::from(p.nth_range(1).start());
    let written = &p.text()[start..end_on_line(p, start)];
    let is_right = p.kind_of_inserted(written).is_some();
    Some(p.header_to_show("if", written, is_right).laros)
}

/// [`refuse_word`] for one that starts a loop as `start` does: what to write has the names in the
/// header after it, where they tell the loop.
pub(super) fn refuse_loop_word(p: &mut Parser<'_>, start: LoopStart) {
    let open = usize::from(p.nth(1) == SyntaxKind::L_PAREN && !has_item_in_parens(p));
    let header = usize::from(p.nth_range(1).start()) + open;
    let header = &p.text()[header..end_on_line(p, header)];
    let advice = advice_for(start, header);
    let advice = advice.unwrap_or_else(|| write_instead(&start.line_over("tasks")));
    let err = p.start();
    let word = Arg::Text(p.current_text().into());
    p.error_here(Code::S159, [word, advice]);
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// Reports at the cursor's word that Laros has nothing `written` so, and what it has `instead`.
pub(super) fn report_word(p: &mut Parser<'_>, written: &str, instead: &str) {
    p.error_here(
        Code::S159,
        [Arg::Text(written.into()), write_instead(instead)],
    );
}

/// Parses the statement of another language at the cursor, in a list of kind `list`, if one
/// starts there.
pub(super) fn parse_borrowed_stmt(p: &mut Parser<'_>, list: StmtList) -> bool {
    let Some(read_as) = borrowed_at(p) else {
        return false;
    };
    match read_as {
        ReadAs::If => control::parse_if_stmt(p, list.of_branch()),
        ReadAs::While => control::parse_while_stmt(p),
        ReadAs::For => for_loop::parse_for_stmt_in(p, list.of_branch()),
        ReadAs::Loop => {
            let m = p.start();
            refuse_word(p);
            parse_block_inner(p, StmtList::Code);
            if p.at(SyntaxKind::KW_WHILE) && !at_header_and_block(p) {
                // `while (…)` ends a `do`, whose own error, said above, has the loop written anew.
                p.bump();
                let ctx = p.ctx().quiet();
                p.with_ctx(ctx, |p| {
                    let _ = control::parse_condition(p, "while");
                });
            }
            m.complete(p, SyntaxKind::ERROR);
        }
        ReadAs::Try | ReadAs::Catch => parse_try(p, list),
        ReadAs::Line => {
            let m = p.start();
            refuse_word(p);
            p.skip_rest_of_line();
            m.complete(p, SyntaxKind::ERROR);
        }
        ReadAs::Switch => {
            let m = p.start();
            refuse_word(p);
            if p.at(SyntaxKind::L_PAREN) {
                misplaced::skip_brackets(p); // its header
            }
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
    let is_word = p.at_contextual_kw("finally")
        || word_at(p).is_some_and(|(.., read_as)| read_as == ReadAs::Catch);
    is_word && matches!(p.nth(1), SyntaxKind::L_PAREN | SyntaxKind::L_BRACE)
}

/// What follows a `catch` or a `finally`: the names in its parentheses, where it has some, and the
/// block that knows them.
fn parse_after_catch(p: &mut Parser<'_>, list: StmtList) {
    let scope = p.start();
    if p.at(SyntaxKind::L_PAREN) {
        parts::parse_parts(p, Names::Values);
        // A string left open in them, as in `catch ("x) {`, swallowed the block's `{`.
        let _ = p.at_swallowed_brace();
    }
    if p.at(SyntaxKind::L_BRACE) {
        parse_block_inner(p, list);
    }
    scope.complete_unless_empty(p, SyntaxKind::BLOCK);
}
