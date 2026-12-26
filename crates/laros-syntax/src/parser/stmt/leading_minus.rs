//! A line that starts with `-` after a complete statement: it could subtract from the line above or
//! start a value of its own, so it's a syntax error (Language specification → Lexical structure →
//! Statements and line breaks; Compiler → 10. The front end → The parser → Where a statement ends).

use laros_base::TextRange;
use laros_diagnostics::{Diagnostic, Edit, messages::S017};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::skip_with_lines_that_go_on;

/// Whether such a `-` stands at the cursor.
fn at_leading_minus(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::MINUS) && p.statement_ends_at_line_break(false)
}

/// Reports such a `-` at the cursor. Its line is a statement of its own.
pub(super) fn report_leading_minus(p: &mut Parser<'_>) {
    if at_leading_minus(p) {
        let minus = p.current_range();
        let error = Diagnostic::new(S017::BelowAStatement {}, p.anchor(minus));
        let error = moved_up(p, error);
        p.record(error, minus);
    }
}

/// `error`, about the `-` at the cursor, with the quick fix that moves it to the end of the line above, unless
/// it stands alone. It isn't safe, since the line may start a value of its own.
fn moved_up(p: &mut Parser<'_>, error: Diagnostic) -> Diagnostic {
    let Some(above) = p.last_token_range().filter(|_| !p.nth_break_before(1)) else {
        return error;
    };
    let taken_out = TextRange::new(p.current_range().start(), p.nth_range(1).start());
    let changes = [
        (TextRange::empty(above.end()), " -".to_owned()),
        (taken_out, String::new()),
    ];
    let edit = Edit {
        safe: false,
        ..p.edit_of(changes)
    };
    error.with_edit(edit)
}

/// Refuses the lines below an item that ends in a value, if they start with a `-`: one error node and
/// one error each. For a list whose items never start with a value, like a record's fields or a file, so
/// the only advice is where the `-` goes. `skip_rest` skips the rest of one of its items. Returns whether
/// such a line stood there.
pub(crate) fn refuse_minus_below<'a>(p: &mut Parser<'a>, skip_rest: fn(&mut Parser<'a>)) -> bool {
    let mut found_one = false;
    while at_leading_minus(p) {
        let minus = p.current_range();
        let error = Diagnostic::new(S017::BelowAField {}, p.anchor(minus));
        // The next one's belongs behind this one, whose line isn't right yet.
        let error = if found_one { error } else { moved_up(p, error) };
        p.record(error, minus);
        found_one = true;
        let err = p.start();
        p.bump_unit();
        skip_with_lines_that_go_on(p, skip_rest);
        err.complete(p, SyntaxKind::ERROR);
    }
    found_one
}
