//! The `then` that some languages write after a condition: `if (a) then b else c` (Language
//! specification → Statements → Statements of other languages). It's one error at the word, and
//! the branch after it reads as if it weren't there.

use laros_base::TextRange;
use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::parser::stmt::misspelled::starts_value_after_word;
use crate::parser::{Parser, expr};

/// What an `if` takes after its condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Branch {
    /// A value, or a block that gives one.
    Value,
    /// A block of statements. In place of one, a statement may stand there without its braces.
    Statement,
    /// A block of markup. In place of one, text goes on, and a `then` in it is a word.
    Markup,
}

/// A `then` that was read, and its error to report once it's known what the `if` is.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Then {
    at: TextRange,
    before_block: bool,
}

impl Then {
    /// Whether the statement lacks the braces of its block, which the error says too.
    pub(crate) const fn stands_for_braces(self) -> bool {
        !self.before_block
    }

    /// Reports it in an `if` whose branches are of kind `branch`. The quick fix takes it out, with the blanks
    /// behind it, where the `if` is right without it.
    pub(crate) fn report(self, p: &mut Parser<'_>, branch: Branch) {
        if !self.before_block && branch != Branch::Value {
            p.error_of_word("then", Place::Statement, self.at); // it needs braces, too
            return;
        }
        let changes = [(p.with_blanks_behind(self.at), String::new())];
        p.error_of_word_with_changes("then", Place::Statement, self.at, changes);
    }
}

/// Reads the `then` at the cursor, straight after the condition of an `if`, if what follows it goes
/// on from no name: `then` is one anywhere else.
pub(crate) fn eat_then(p: &mut Parser<'_>, branch: Branch) -> Option<Then> {
    if !p.at_contextual_kw("then") {
        return None;
    }
    let before_block = p.nth(1) == SyntaxKind::L_BRACE;
    if !before_block && (branch == Branch::Markup || !is_before_branch(p, branch)) {
        return None;
    }
    let at = p.current_range();
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
    Some(Then { at, before_block })
}

/// Whether a branch with no braces follows the `then` at the cursor, on its line or on one indented
/// further.
fn is_before_branch(p: &mut Parser<'_>, branch: Branch) -> bool {
    let next = p.nth(1);
    let is_statement = branch == Branch::Statement;
    if !p.nth_break_before(1) {
        return starts_value_after_word(p, 1)
            || (is_statement
                && (starts_statement(next)
                    || (next == SyntaxKind::NAME && !expr::is_infix_word(p, 1))));
    }
    let then = p.current_token_start();
    let below = p.nth_range(1).start().into();
    p.line_indent_width(below) > p.line_indent_width(then)
        && (expr::is_primary_start(next) || (is_statement && starts_statement(next)))
}

/// Whether a token of `kind` starts a statement that's no value.
const fn starts_statement(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::KW_RETURN
            | SyntaxKind::KW_BREAK
            | SyntaxKind::KW_CONTINUE
            | SyntaxKind::KW_FOR
            | SyntaxKind::KW_WHILE
            | SyntaxKind::KW_MUT
    )
}
