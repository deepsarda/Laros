//! The `end` between two items of a `Lines(X)` list or of a file: a line break, or a `;`
//! (Language specification → How to read this specification → Grammar notation; Language
//! specification → Lexical structure → Statements and line breaks; Language specification → Modules
//! → Imports).

use laros_base::TextRange;
use laros_diagnostics::{Edit, Message, messages::S067};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::{Checkpoint, Parser};

/// Checks the `end` between the items of one list whose items stand on lines: a block's
/// statements, a `match`'s arms, the functions of an `interface` or an `impl`, an `env`
/// block's declarations, a `tokens` block's groups, and a file's imports and declarations.
///
/// An item that starts on the line of the one before it, with no `;` between them, is one
/// error at its first token, and one per line. The item still parses, so its names resolve.
/// Nothing is certain about what was meant (`foo bar` may be `foo(bar)`), so the error has
/// no safe fix.
#[derive(Debug, Default)]
pub(crate) struct LineItems {
    /// The item before the cursor ended cleanly, and nothing has ended it yet.
    prev_needs_end: bool,
    /// This line has reported a missing end already.
    line_reported: bool,
    /// The items are the cases of a `match`.
    are_cases: bool,
}

/// One item of a [`LineItems`] list, from [`LineItems::start`] to [`LineItems::finish`].
#[derive(Debug)]
pub(crate) struct LineItem {
    shares_line: bool,
    first_token: TextRange,
    before: Checkpoint,
}

impl LineItems {
    /// The list of a `match`'s cases.
    pub(crate) fn of_cases() -> Self {
        Self {
            are_cases: true,
            ..Self::default()
        }
    }

    /// Records that something other than an item ended the one before the cursor: a `;`,
    /// or a stray token reported on its own.
    pub(crate) const fn separated(&mut self) {
        self.prev_needs_end = false;
    }

    /// Eats a `;`, which ends the item before it, or, in an example, the placeholder for an item
    /// left out, and returns whether there was either. The placeholder takes an item's place, so
    /// one on the line of another item needs an end between them as two items do. For a list whose
    /// items are no values: a list of statements reads a placeholder as the value it stands for.
    pub(crate) fn eat_end_or_placeholder(&mut self, p: &mut Parser<'_>) -> bool {
        if p.eat(SyntaxKind::SEMI) {
            self.separated();
            return true;
        }
        if !p.placeholder_at(0) {
            return false;
        }
        let item = self.start(p);
        p.eat_placeholder_item();
        self.finish(p, item);
        true
    }

    /// Takes the `;`s at the cursor that stand where an item goes, as in `a;; b`: one
    /// error node with one error, since one `;` ends an item and two in a row are a syntax error
    /// (Language specification → How to read this specification → Grammar notation).
    pub(crate) fn skip_extra_semis(&mut self, p: &mut Parser<'_>) {
        let from = p.checkpoint();
        let err = p.start();
        p.bump();
        while p.at(SyntaxKind::SEMI) && !p.current_break_before() {
            p.bump();
        }
        if let Some(semis) = p.span_since(from) {
            p.error_leftover_to_remove(semis);
        }
        err.complete(p, SyntaxKind::ERROR);
        self.separated();
    }

    /// Whether the cursor stands straight after an item that parsed cleanly, with nothing
    /// that ended it yet.
    pub(crate) const fn after_clean_item(&self) -> bool {
        self.prev_needs_end
    }

    /// Starts an item at the current token.
    pub(crate) fn start(&mut self, p: &mut Parser<'_>) -> LineItem {
        let break_before = p.current_break_before();
        if break_before {
            p.leave_broken_string();
            self.line_reported = false;
        }
        LineItem {
            shares_line: self.prev_needs_end && !self.line_reported && !break_before,
            first_token: p.current_range(),
            before: p.checkpoint(),
        }
    }

    /// Ends an item, and eats one `;` after it. An item that shares its line with the one before it is
    /// reported only when it parsed cleanly: one with an error of its own already says what's wrong
    /// on that line.
    pub(crate) fn finish(&mut self, p: &mut Parser<'_>, item: LineItem) {
        let clean = p.clean_since(item.before);
        if item.shares_line
            && clean
            && let Some(span) = p.span_since(item.before)
        {
            let message: Message = if self.are_cases {
                S067::TwoCases {}.into()
            } else {
                S067::TwoThings {}.into()
            };
            report_missing_end(p, message, item.first_token, span);
            self.line_reported = true;
        }
        let semi = p.eat(SyntaxKind::SEMI);
        self.prev_needs_end = clean && !semi;
    }
}

/// Reports with `message` that the item with its text at `span`, which starts with the token at `first`, stands on the
/// line of the one before it, with nothing between them.
fn report_missing_end(p: &mut Parser<'_>, message: Message, first: TextRange, span: TextRange) {
    let first_line = first_line_of(p.text(), span);
    p.error_said_at(message, first, first_line);
    let start = usize::from(first.start());
    let before = p.text()[..start].trim_end_matches([' ', '\t']).len();
    let line = &p.text()[p.line_starts[p.next_line(start).saturating_sub(1)]..];
    let indent = &line[..line.len() - line.trim_start_matches([' ', '\t']).len()];
    let gap = p.anchor(range_usize(before, start));
    p.fix_last_error(Edit::unsafe_replace(gap, format!("\n{indent}")));
}

/// The first line of the text in `span`, without the spaces at its end: an item as a
/// message quotes it.
pub(crate) fn first_line_of(text: &str, span: TextRange) -> TextRange {
    let start = usize::from(span.start());
    let item = &text[span];
    let line = item.lines().next().unwrap_or_default().trim_end();
    range_usize(start, start + line.len())
}
