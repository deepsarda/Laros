//! Statements of other languages that Laros writes another way: `elif`, `switch`, `try`, `throw`
//! and the like. Each is one error at its word, which names what Laros has, and the blocks it
//! holds are still read, so what's in them is known.

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::expr::write_instead;
use crate::parser::parts::{self, Names};
use crate::parser::stmt::{StmtList, control, for_loop, misplaced, parse_block_inner};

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
    /// `throw value`: nothing of its line stands anywhere else.
    Line,
    /// `switch (value) { case … }`: its braces hold no statements.
    Switch,
}

/// Each word, what Laros writes instead, and what it's read as.
const WORDS: [(&str, &str, ReadAs); 11] = [
    ("elif", "else if (…) { … }", ReadAs::If),
    ("elsif", "else if (…) { … }", ReadAs::If),
    ("elseif", "else if (…) { … }", ReadAs::If),
    ("unless", "if (!(…)) { … }", ReadAs::If),
    ("until", "while (!(…)) { … }", ReadAs::While),
    ("foreach", "for (Task task of tasks) { … }", ReadAs::For),
    ("do", "while (…) { … }", ReadAs::Loop),
    ("loop", "while (true) { … }", ReadAs::Loop),
    ("switch", "match (…) { … }", ReadAs::Switch),
    (
        "try",
        "match (…) { Ok(value) => …; Err(error) => … }",
        ReadAs::Try,
    ),
    ("throw", "return Err(…)", ReadAs::Line),
];

/// The word at the cursor, when it's one of the table.
fn word_at(p: &mut Parser<'_>) -> Option<(&'static str, ReadAs)> {
    if !p.at(SyntaxKind::NAME) {
        return None;
    }
    let text = p.current_text();
    WORDS
        .iter()
        .find(|(word, ..)| *word == text)
        .map(|&(_, instead, read_as)| (instead, read_as))
}

/// Whether another language has a statement that starts with `word`, and Laros has none.
pub(super) fn is_borrowed_word(word: &str) -> bool {
    WORDS.iter().any(|(borrowed, ..)| *borrowed == word)
}

/// The word at the cursor when it starts the statement it does elsewhere: with a block or a
/// header and a block after it, or, for `throw`, a value on its line. Otherwise it's a name.
fn borrowed_at(p: &mut Parser<'_>) -> Option<(&'static str, ReadAs)> {
    let (instead, read_as) = word_at(p)?;
    let starts = match read_as {
        ReadAs::If | ReadAs::While | ReadAs::For | ReadAs::Switch => at_header_and_block(p),
        ReadAs::Loop | ReadAs::Try => p.nth(1) == SyntaxKind::L_BRACE,
        ReadAs::Line => {
            !p.nth_break_before(1)
                && matches!(
                    p.nth(1),
                    SyntaxKind::NAME | SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING
                )
        }
    };
    starts.then_some((instead, read_as))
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
    let mut depth = 0usize;
    for n in open..open + LONGEST_HEADER {
        match p.nth(n) {
            SyntaxKind::L_PAREN => depth += 1,
            SyntaxKind::R_PAREN if depth == 1 => return Some(n),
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
    p.at(SyntaxKind::NAME)
        && matches!(p.current_text(), "elif" | "elsif" | "elseif")
        && (!p.current_break_before() || at_header_and_block(p))
}

/// The word at the cursor, in an error node with its one error.
pub(super) fn refuse_word(p: &mut Parser<'_>) {
    let Some((instead, _)) = word_at(p) else {
        return;
    };
    let err = p.start();
    let word = p.current_text();
    report_word(p, word, instead);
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
    let Some((_, read_as)) = borrowed_at(p) else {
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
        ReadAs::Try => parse_try(p, list),
        ReadAs::Line => {
            let m = p.start();
            refuse_word(p);
            p.skip_rest_of_line();
            m.complete(p, SyntaxKind::ERROR);
        }
        ReadAs::Switch => {
            let m = p.start();
            refuse_word(p);
            misplaced::skip_brackets(p); // its header
            if p.at(SyntaxKind::L_BRACE) {
                misplaced::skip_brackets(p);
            }
            m.complete(p, SyntaxKind::ERROR);
        }
    }
    true
}

/// `try { … } catch (e) { … } finally { … }`, from its `try`.
fn parse_try(p: &mut Parser<'_>, list: StmtList) {
    let m = p.start();
    let list = list.of_branch();
    refuse_word(p);
    parse_block_inner(p, list);
    while (p.at_contextual_kw("catch") || p.at_contextual_kw("finally"))
        && matches!(p.nth(1), SyntaxKind::L_PAREN | SyntaxKind::L_BRACE)
    {
        p.bump();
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
    m.complete(p, SyntaxKind::ERROR);
}
