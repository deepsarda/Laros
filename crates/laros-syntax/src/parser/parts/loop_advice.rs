//! What to write instead of a loop whose item is taken apart, with the names in the code where it
//! has them (Language specification → Statements → Statements of other languages).

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;
use crate::loop_text::{LoopStart, PairOf, is_path, loop_over_pairs, one_of};
use crate::parser::Parser;
use crate::parser::ahead::{code_at, end_on_line};
use crate::parser::parts::advice::{FirstRead, first_read};
use crate::parser::parts::is_word_before_list;
use crate::parser::parts::type_end::end_of_type;

/// The advice for a loop whose item is taken apart into `parts`. Braces name an item's fields, `{
/// id, title }`, and brackets what an entry of a map holds, `[name, age]`. In parentheses, `(todo,
/// i)`, or with their types, `Todo todo, number i`, they're what `named` says. Where the list
/// tells what its pairs are, as `todos.entries()` does, that's what counts.
pub(in crate::parser) fn loop_instead(
    p: &mut Parser<'_>,
    start: LoopStart,
    parts: TextRange,
    named: PairOf,
) -> Arg {
    let first = code_at(p, parts.start().into());
    let is_word = matches!(&p.text()[first.start..first.end], "let" | "const" | "var");
    let open = if is_word {
        code_at(p, first.end)
    } else {
        first
    };
    let list = list_after(p, parts.end().into());
    match open.kind {
        SyntaxKind::L_BRACE => {
            let list = Some(list).filter(|list| is_path(list)).unwrap_or("rows");
            loop_over_items(start, list, first_read(p, open.start))
        }
        SyntaxKind::L_BRACKET => loop_over_pairs(start, list, PairOf::Map),
        _ => loop_over_pairs(start, list, named),
    }
}

/// A loop over the items of `list`, `Row row of rows`, whose block reads the field that `first` has
/// named.
fn loop_over_items(start: LoopStart, list: &str, first: Option<FirstRead<'_>>) -> Arg {
    if list.ends_with(".entries") {
        return loop_over_pairs(start, list, PairOf::Map);
    }
    let instead = start.line_over(list);
    let item = one_of(list);
    let read = first.map_or_else(|| ".id".to_owned(), |first| first.read);
    let args = [instead, format!("{item}{read}")].map(|code| Arg::Text(code.into()));
    Arg::Note(NoteId::ReadFieldsInTheBlock, args.into())
}

/// The list after an item that ends at byte `at`: past its type, and an `of`, an `in` or a
/// `:= range`.
fn list_after<'a>(p: &mut Parser<'a>, at: usize) -> &'a str {
    let mut word = code_at(p, at);
    if word.kind == SyntaxKind::COLON {
        let after_type = end_of_type(p, word.end).next;
        if is_word_before_list(p, after_type) {
            word = after_type;
        }
    }
    let written = |start: usize, end: usize| &p.text()[start..end];
    let mut start = word.end;
    if word.kind == SyntaxKind::COLON {
        let eq = code_at(p, word.end);
        let range = code_at(p, eq.end);
        if eq.kind != SyntaxKind::EQ || written(range.start, range.end) != "range" {
            return "";
        }
        start = range.end;
    } else if !matches!(written(word.start, word.end), "of" | "in") {
        return "";
    }
    written(start, end_on_line(p, start)).trim()
}
