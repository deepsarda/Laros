//! Statements of other languages that Laros writes another way: `elif`, `switch`, `try`, `throw`
//! and the like. Each is one error at its word, which names what Laros has, and the blocks it
//! holds are still read, so what's in them is known.
//!
//! A misspelling of one, like `swich (a) { … }`, has the same error (Language specification →
//! Statements → Statements of other languages). A person's own name may be a letter away from one
//! too, so it's a misspelling only with parentheses and a block after it, as no name has them.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId, messages::S159};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{code_at, end_on_line};
use crate::parser::expr::{is_name_of_file, read_matched_value, write_instead};
use crate::parser::loop_text::{LoopStart, advice_for};
use crate::parser::markup::{else_if_instead, match_instead, opposite, parens_after, shown};
use crate::parser::parts::{self, Names};
use crate::parser::stmt::block_below::has_block;
use crate::parser::stmt::for_loop::{end_after_key, parse_for_stmt_in};
use crate::parser::stmt::parens::{after_parens, is_word};
use crate::parser::stmt::past_parens::are_around_a_part;
use crate::parser::stmt::thrown::parse_throw;
use crate::parser::stmt::{StmtList, control, in_while, misplaced, misspelled, parse_block_inner};
use crate::parser::{Checkpoint, Parser};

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

/// What Laros writes in place of a word. Its header is the person's own, with Laros's operators.
#[derive(Debug, Clone, Copy)]
enum Instead {
    /// This, whatever follows the word.
    Line(&'static str),
    /// An `else if`.
    ElseIf,
    /// The statement of this keyword, with the opposite of the word's condition.
    Opposite(&'static str),
    /// A `match` of the word's value.
    Match,
}

/// A word, what Laros writes instead, and what it's read as.
type Word = (&'static str, Instead, ReadAs);

/// What Laros has in place of a `try` and its `catch`.
const MATCH_ON_RESULT: Instead = Instead::Line("match (…) { Ok(value) => …; Err(error) => … }");

/// What Laros has in place of a loop with no header, which a `break` leaves.
const ENDLESS_WHILE: Instead = Instead::Line("while (true) { … }");

const WORDS: [Word; 12] = [
    ("elif", Instead::ElseIf, ReadAs::If),
    ("elsif", Instead::ElseIf, ReadAs::If),
    ("elseif", Instead::ElseIf, ReadAs::If),
    ("unless", Instead::Opposite("if"), ReadAs::If),
    ("until", Instead::Opposite("while"), ReadAs::While),
    (
        "foreach",
        Instead::Line("for (Task task of tasks) { … }"),
        ReadAs::For,
    ),
    ("do", ENDLESS_WHILE, ReadAs::Loop),
    ("loop", ENDLESS_WHILE, ReadAs::Loop),
    ("switch", Instead::Match, ReadAs::Switch),
    ("try", MATCH_ON_RESULT, ReadAs::Try),
    ("catch", MATCH_ON_RESULT, ReadAs::Catch),
    ("throw", Instead::Line("return Err(…)"), ReadAs::Line),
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
    if !has_block(p, 0) {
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
pub(in crate::parser) fn is_borrowed_word(word: &str) -> bool {
    WORDS.iter().any(|(borrowed, ..)| *borrowed == word)
}

/// What the word at the cursor is read as when it starts the statement it does elsewhere: with a
/// block or a header and a block after it, or, for `throw`, a value on its line. Otherwise it's a
/// name.
fn borrowed_at(p: &mut Parser<'_>) -> Option<ReadAs> {
    let (.., read_as) = word_at(p)?;
    let starts = match read_as {
        ReadAs::Catch => has_block(p, 0),
        ReadAs::If | ReadAs::While | ReadAs::For | ReadAs::Switch => {
            has_block(p, 0) || at_bare_header(p) == Some(SyntaxKind::L_BRACE)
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

/// Whether `( … ) {` follows the word at the cursor, or `( … ):`, as Python writes it.
fn at_header_and_body(p: &mut Parser<'_>) -> bool {
    has_block(p, 0) || after_parens(p, 1).is_some_and(|after| after.kind == SyntaxKind::COLON)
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
    after_parens(p, 1).is_some_and(|after| is_word(p, after, "of") || is_word(p, after, "in"))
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
    let err = p.start();
    report_instead(p, instead);
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// Reports the word at the cursor, and writes what Laros has `instead` with what the word's header
/// holds.
fn report_instead(p: &mut Parser<'_>, instead: Instead) {
    let header = header_after_word(p);
    let advice = match instead {
        Instead::Line(line) => write_instead(line),
        Instead::ElseIf => else_if_instead(p, header),
        Instead::Opposite(keyword) => opposite(p, header).write_instead(keyword),
        Instead::Match => match_instead(p, "match", header),
    };
    let word = Arg::Text(p.current_text().into());
    p.error_here(S159 { word, fix: advice });
}

/// What stands in the header after the word at the cursor: in its parentheses, or before its block
/// where none are around all of it.
fn header_after_word(p: &mut Parser<'_>) -> Option<TextRange> {
    if p.nth(1) == SyntaxKind::L_PAREN && !are_around_a_part(p, 1) {
        let word = p.current_range();
        let (inside, _) = parens_after(p, word.end().into())?;
        return Some(inside);
    }
    at_bare_header(p)?;
    let start = usize::from(p.nth_range(1).start());
    Some(range_usize(start, end_on_line(p, start)))
}

/// Whether the `while (a)` or the `until (a)` that ends a `do { … }` stands at the cursor, after its
/// block. With a block of its own, a `while` is another loop.
fn at_last_test(p: &mut Parser<'_>) -> bool {
    let is_test = if p.at(SyntaxKind::KW_WHILE) {
        true
    } else if !p.at_contextual_kw("until") {
        false
    } else if p.current_break_before() {
        // On a line of its own, it may be a call.
        p.nth(1) == SyntaxKind::L_PAREN && !is_name_of_file(p, "until")
    } else {
        p.nth(1) == SyntaxKind::L_PAREN || misspelled::starts_value_after_word(p, 1)
    };
    is_test && !has_block(p, 0)
}

/// What the [last test](at_last_test) at the cursor tests: what its parentheses hold, or the rest of its
/// line where none are around all of it. `None` where that's nothing, or a `(` left open.
fn tested_last(p: &mut Parser<'_>) -> Option<TextRange> {
    if p.nth(1) == SyntaxKind::L_PAREN && !are_around_a_part(p, 1) {
        return header_after_word(p);
    }
    let start = usize::from(p.nth_range(1).start());
    let end = end_on_line(p, start);
    (!p.nth_break_before(1) && end > start).then(|| range_usize(start, end))
}

/// Reads the [last test](at_last_test) at the cursor, and has the error of its `do` at `word`, reported
/// since `from`, write it. The block runs before the test, so that's the last line of a loop that a
/// `break` leaves.
fn parse_last_test(p: &mut Parser<'_>, word: TextRange, from: Checkpoint) {
    if let Some(tested) = tested_last(p) {
        let ends = if p.at(SyntaxKind::KW_WHILE) {
            opposite(p, Some(tested))
        } else {
            shown(p, "if", Some(tested))
        };
        let line = format!("while (true) {{ …; if ({}) {{ break }} }}", ends.code);
        let advice = ends.with_texts(&line, NoteId::WriteInstead, NoteId::WriteInsteadOrInAText);
        if let Some(own) = p.error_since(from, Code::S159, word) {
            p.amend_advice(own, |_| Some(advice));
        }
    }
    p.bump();
    let _ = control::parse_condition_of(p, false, "while");
}

/// [`refuse_word`] for one that starts a loop as `start` does: what to write has the names in the
/// header after it, where they tell the loop.
pub(super) fn refuse_loop_word(p: &mut Parser<'_>, start: LoopStart) {
    let open = usize::from(p.nth(1) == SyntaxKind::L_PAREN && !has_item_in_parens(p));
    let header = usize::from(p.nth_range(1).start()) + open;
    let end = end_on_line(p, header);
    let end = end_after_key(p, end);
    let advice = advice_for(p, start, header..end);
    let advice = advice.unwrap_or_else(|| write_instead(&start.line_over("tasks")));
    let err = p.start();
    let word = Arg::Text(p.current_text().into());
    p.error_here(S159 { word, fix: advice });
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// Reports at the cursor's word that Laros has nothing `written` so, and what it has `instead`.
pub(super) fn report_word(p: &mut Parser<'_>, written: &str, instead: &str) {
    p.error_here(S159 {
        word: written,
        fix: write_instead(instead),
    });
}

/// Reports the `switch` at the cursor, or a misspelling of it. `None` when the word is none.
pub(super) fn report_switch(p: &mut Parser<'_>) -> Option<()> {
    let Some((_, instead, ReadAs::Switch)) = word_at(p) else {
        return None;
    };
    report_instead(p, instead);
    Some(())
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
        ReadAs::For => parse_for_stmt_in(p, list.of_branch()),
        ReadAs::Loop => {
            let m = p.start();
            let (word, from) = (p.current_range(), p.checkpoint());
            refuse_word(p);
            in_while(p, |p| parse_block_inner(p, StmtList::Code));
            if at_last_test(p) {
                parse_last_test(p, word, from);
            }
            m.complete(p, SyntaxKind::ERROR);
        }
        ReadAs::Try | ReadAs::Catch => parse_try(p, list),
        ReadAs::Line => parse_throw(p),
        ReadAs::Switch => {
            let m = p.start();
            refuse_word(p);
            let _ = control::parse_header_of_word(p, "match", |p| read_matched_value(p, "match"));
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
