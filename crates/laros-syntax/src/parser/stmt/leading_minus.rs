//! A line that starts with `-` after a complete statement: it could subtract from the line above or
//! start a value of its own, so it's a syntax error (Language specification → Lexical structure →
//! Statements and line breaks; Compiler → 10. The front end → The parser → Where a statement ends).

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId, messages::S017};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::decls::skip_with_lines_that_go_on;
use crate::parser::lines::first_line_of;
use crate::parser::{Checkpoint, Parser};

/// Such a `-`, whose line is still to be read.
pub(super) struct LeadingMinus {
    minus: TextRange,
    before: Checkpoint,
}

impl LeadingMinus {
    /// The one at the cursor.
    pub(super) fn at_cursor(p: &mut Parser<'_>) -> Option<Self> {
        (p.at(SyntaxKind::MINUS) && p.statement_ends_at_line_break(false)).then(|| Self {
            minus: p.current_range(),
            before: p.checkpoint(),
        })
    }

    /// Reports it, once `line`, the `-` and its value, is read: its advice writes the value.
    pub(super) fn report(self, p: &mut Parser<'_>, line: Option<TextRange>) {
        let read_whole = p.clean_since(self.before);
        let value = line.map_or(self.minus, |line| after_minus(p, line));
        let value = if value.is_empty() {
            Arg::Text("value".into())
        } else if read_whole && is_short(p, value) {
            p.quote(value)
        } else {
            Arg::Text("…".into())
        };
        let fix = Arg::Note(NoteId::PutMinusAboveOrInParentheses, [value].into());
        p.error_at(S017 { fix }, self.minus);
    }
}

/// Refuses the line below an item that ends in a value, if it starts with a `-`: one error node and
/// one error. For a list whose items never start with a value, like a record's fields or a file, so
/// the only advice is where the `-` goes. `skip_rest` skips the rest of one of its items. Returns whether
/// such a line stood there.
pub(crate) fn refuse_minus_below<'a>(p: &mut Parser<'a>, skip_rest: fn(&mut Parser<'a>)) -> bool {
    let Some(LeadingMinus { minus, .. }) = LeadingMinus::at_cursor(p) else {
        return false;
    };
    p.error_at(
        S017 {
            fix: NoteId::PutMinusAbove,
        },
        minus,
    );
    let err = p.start();
    p.bump_unit();
    skip_with_lines_that_go_on(p, skip_rest);
    err.complete(p, SyntaxKind::ERROR);
    true
}

/// `line` without the `-` it starts with, and the space after that.
fn after_minus(p: &Parser<'_>, line: TextRange) -> TextRange {
    let value = p.text()[line]
        .strip_prefix('-')
        .unwrap_or_default()
        .trim_start();
    let end = usize::from(line.end());
    range_usize(end - value.len(), end)
}

/// Whether a message can write out `value`: it stands on one line, and isn't long.
fn is_short(p: &Parser<'_>, value: TextRange) -> bool {
    const MAX_SHOWN_CHARS: usize = 60;
    first_line_of(p.text(), value) == value && p.text()[value].chars().count() <= MAX_SHOWN_CHARS
}
