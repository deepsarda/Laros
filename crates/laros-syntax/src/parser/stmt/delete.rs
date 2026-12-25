//! JavaScript's `delete a.b` (Language specification → Statements → Statements of other
//! languages): one error at its word, whose advice is by what it deletes. Where a `?.` steps through
//! a value that may be `null`, as in `delete a?.b`, the advice tests that value first.

use std::ops::Range;

use laros_diagnostics::{Arg, NoteId, messages::S159};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::stmt::{StmtList, ends_line};

/// How many tokens an index is read ahead: past that, the line is told as any other is.
const LONGEST_INDEX: usize = 64;

/// Parses the `delete` at the cursor, in a list of kind `list`, if one starts there.
pub(super) fn parse_delete(p: &mut Parser<'_>, list: StmtList) -> bool {
    if !p.at_contextual_kw("delete") || p.nth_break_before(1) {
        return false;
    }
    let Some(advice) = advice_at(p, list) else {
        return false;
    };
    let m = p.start();
    p.error_here(S159 {
        word: "delete",
        fix: advice,
    });
    p.bump();
    p.skip_rest_of_line();
    m.complete(p, SyntaxKind::ERROR);
    true
}

/// What stands last in what's deleted.
enum Last {
    /// A field.
    Field,
    /// An item of a list, at a position.
    Item(Range<usize>),
    /// An entry of a map, at a key.
    Entry(Range<usize>),
}

/// What to write for the `delete` at the cursor, if a variable, or a field or an item
/// of one, is all that follows it on its line. In markup's own code, two words are a line of text.
fn advice_at(p: &mut Parser<'_>, list: StmtList) -> Option<Arg> {
    let first = p.nth(1);
    if !matches!(first, SyntaxKind::NAME | SyntaxKind::KW_SELF) {
        return None;
    }
    if ends_line(p, 2) {
        let is_variable = first == SyntaxKind::NAME && list != StmtList::UiBody;
        let advice = Arg::Note(NoteId::NoDeleteOfAVariable, [].into());
        return is_variable.then_some(advice);
    }
    let start = usize::from(p.nth_range(1).start());
    let mut end = usize::from(p.nth_range(1).end());
    let mut last = None;
    // Where the values before a `?.` end.
    let mut nullable = Vec::new();
    let mut has_index = false;
    loop {
        let next = code_at(p, end);
        let ends = matches!(
            next.kind,
            SyntaxKind::EOF | SyntaxKind::SEMI | SyntaxKind::R_BRACE
        );
        if ends || next.break_before {
            break;
        }
        match next.kind {
            SyntaxKind::DOT | SyntaxKind::QUESTION_DOT => {
                if next.kind == SyntaxKind::QUESTION_DOT {
                    // A test says nothing of an item that's read again after it.
                    if has_index {
                        return None;
                    }
                    nullable.push(end);
                }
                let field = code_at(p, next.end);
                if field.kind != SyntaxKind::NAME && !field.kind.is_reserved_keyword() {
                    return None;
                }
                end = field.end;
                last = Some((Last::Field, end));
            }
            SyntaxKind::L_BRACKET => {
                let index = index_at(p, next.end)?;
                let removed = if index.is_position {
                    Last::Item(index.text)
                } else {
                    Last::Entry(index.text)
                };
                last = Some((removed, end));
                end = index.end;
                has_index = true;
            }
            _ => return None,
        }
    }
    let (last, end) = last?;
    if !nullable.is_empty() {
        return Some(test_for_null(p, start..end, &nullable, last));
    }
    let (advice, index) = match last {
        Last::Field => (NoteId::SetTheFieldToNull, None),
        Last::Item(index) => (NoteId::RemoveAtThePosition, Some(index)),
        Last::Entry(index) => (NoteId::RemoveTheEntry, Some(index)),
    };
    let args = [Some(start..end), index].into_iter().flatten();
    let args = args.map(|part| Arg::Text(in_laros(p, part).into()));
    Some(Arg::Note(advice, args.collect()))
}

/// The code in `range`, which is skipped, as Laros writes it.
fn in_laros(p: &Parser<'_>, range: Range<usize>) -> String {
    p.value_in_laros(range_usize(range.start, range.end))
}

/// `if (a != null) { a.b = null }` for `a?.b`: `whole` is what's deleted or holds what is, which is
/// `last` in it, and a `?.` stands where each of `nullable` ends.
fn test_for_null(p: &Parser<'_>, whole: Range<usize>, nullable: &[usize], last: Last) -> Arg {
    let first_end = nullable.first().copied().unwrap_or(whole.end);
    let tested = in_laros(p, whole.start..first_end);
    // With more than one, each value on the way is to be tested in its turn.
    let removes = if nullable.len() > 1 {
        "…".to_owned()
    } else {
        // Only fields stand behind the `?.`.
        let after = p.text()[first_end..whole.end].trim();
        let target = format!("{tested}{}", after.replacen("?.", ".", 1));
        match last {
            Last::Field => format!("{target} = null"),
            Last::Item(index) => format!("{target}.removeAt({})", in_laros(p, index)),
            Last::Entry(index) => format!("{target}.remove({})", in_laros(p, index)),
        }
    };
    let args = [tested, removes].map(|code| Arg::Text(code.into()));
    Arg::Note(NoteId::TestForNullFirst, args.into())
}

/// What stands between an item's `[` and `]`.
struct Index {
    text: Range<usize>,
    /// It's a number, as a list's is.
    is_position: bool,
    /// Where the `]` ends.
    end: usize,
}

/// The index that starts at byte `at`, if it's on one line.
fn index_at(p: &Parser<'_>, at: usize) -> Option<Index> {
    let first = code_at(p, at);
    let mut depth = 0usize;
    let mut token = first;
    for read in 0..LONGEST_INDEX {
        if token.break_before {
            return None;
        }
        match token.kind {
            SyntaxKind::EOF => return None,
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => depth += 1,
            SyntaxKind::R_BRACKET if depth == 0 => {
                return (read > 0).then_some(Index {
                    text: at..token.start,
                    is_position: read == 1 && first.kind == SyntaxKind::NUMBER,
                    end: token.end,
                });
            }
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                depth = depth.checked_sub(1)?;
            }
            _ => {}
        }
        token = code_at(p, token.end);
    }
    None
}
