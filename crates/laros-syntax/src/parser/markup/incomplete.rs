//! An `@if`, `@for`, `@match` or `@catch` that lacks its parentheses or its braces: one error at the
//! keyword (Language specification → Markup → Modes → Back to code with @, rule 3). With no parentheses,
//! the lexer reads one as the keyword where a `{` follows on its line, and what stands before that is read
//! as its header.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::AtKeyword;
use crate::parser::cursor::Checkpoint;
use crate::parser::{HeaderEnd, Parser};

/// Reads the header of the `@` keyword at `keyword`, just consumed, with `read`, and reports the keyword
/// where that has no parentheses.
pub(super) fn read_header(
    p: &mut Parser<'_>,
    keyword: TextRange,
    read: impl FnOnce(&mut Parser<'_>) -> HeaderEnd,
) -> HeaderEnd {
    if p.at(SyntaxKind::L_PAREN) {
        return read(p);
    }
    let before = p.checkpoint();
    let end = read(p);
    let header = right_header(p, before);
    report_no_parens(p, keyword, header);
    end
}

/// Reports the `@` keyword at `keyword`, whose header has no parentheses. The quick fix writes them around
/// that `header` where they're all it lacks. It may be a word of a sentence with braces behind it too, so
/// the fix isn't safe.
pub(super) fn report_no_parens(p: &mut Parser<'_>, keyword: TextRange, header: Option<TextRange>) {
    let Some(message) = AtKeyword::of(&p.text()[keyword]).map(|written| written.incomplete())
    else {
        return; // another language's word, which has its own error
    };
    if let Some(header) = header {
        let right = format!("({})", &p.text()[header]);
        p.error_with_unsafe_fix(message, keyword, header, right);
    } else {
        p.error_at(message, keyword);
    }
}

/// The header read since `before`, where nothing in it is wrong or missing.
fn right_header(p: &mut Parser<'_>, before: Checkpoint) -> Option<TextRange> {
    let is_right = p.clean_since(before) && p.at(SyntaxKind::L_BRACE);
    p.span_since(before).filter(|_| is_right)
}

/// Reports the `@` keyword at `keyword` where its header is whole and no `{` stands at the cursor, after
/// that. Returns whether it did: any other keyword isn't incomplete, but lacks its `{` there.
pub(super) fn report_no_braces(p: &mut Parser<'_>, keyword: TextRange) -> bool {
    let written = AtKeyword::of(&p.text()[keyword]);
    let Some(message) = written.map(|written| written.incomplete()) else {
        return false;
    };
    // A comment never closed may hide it, and is the one mistake then.
    let found = p.current_range();
    p.error_said_at(message, found, keyword);
    true
}
