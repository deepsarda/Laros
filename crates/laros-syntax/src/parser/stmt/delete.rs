//! JavaScript's `delete a.b` (Language specification → Statements → Statements of other
//! languages): one error at its word, whose advice is by what it deletes.

use std::ops::Range;

use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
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
    p.error_here(Code::S159, [Arg::Text("delete".into()), advice]);
    p.bump();
    p.skip_rest_of_line();
    m.complete(p, SyntaxKind::ERROR);
    true
}

/// What to write for the `delete` at the cursor, if a variable, or a field or an item of one, is all
/// that follows it on its line. In markup's own code, two words are a line of text.
fn advice_at(p: &mut Parser<'_>, list: StmtList) -> Option<Arg> {
    let first = p.nth(1);
    if !matches!(first, SyntaxKind::NAME | SyntaxKind::KW_SELF) {
        return None;
    }
    if ends_line(p, 2) {
        let is_variable = first == SyntaxKind::NAME && list != StmtList::UiBody;
        return is_variable.then(|| Arg::Note(NoteId::NoDeleteOfAVariable, [].into()));
    }
    let start = usize::from(p.nth_range(1).start());
    let mut end = usize::from(p.nth_range(1).end());
    let mut last = None;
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
            SyntaxKind::DOT => {
                let field = code_at(p, next.end);
                if field.kind != SyntaxKind::NAME && !field.kind.is_reserved_keyword() {
                    return None;
                }
                end = field.end;
                last = Some((NoteId::SetTheFieldToNull, end, None));
            }
            SyntaxKind::L_BRACKET => {
                let index = index_at(p, next.end)?;
                let call = if index.is_position {
                    NoteId::RemoveAtThePosition
                } else {
                    NoteId::RemoveTheEntry
                };
                last = Some((call, end, Some(index.text)));
                end = index.end;
            }
            _ => return None,
        }
    }
    let (advice, end, index) = last?;
    let text = |range: Range<usize>| Arg::Text(p.text()[range].trim().into());
    let args = [Some(start..end), index].into_iter().flatten().map(text);
    Some(Arg::Note(advice, args.collect()))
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
