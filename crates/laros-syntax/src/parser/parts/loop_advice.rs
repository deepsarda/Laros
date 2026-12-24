//! What to write instead of a loop whose item is taken apart, with the names in the code where it
//! has them (Language specification → Statements → Statements of other languages).

use std::ops::Range;

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at, end_on_line};
use crate::parser::foreign::TypeAt;
use crate::parser::loop_text::{LoopStart, PairOf, Tokens, loop_over_pairs, one_of, one_of_type};
use crate::parser::parts::advice::{FirstRead, first_read};
use crate::parser::parts::is_word_before_list;
use crate::parser::parts::prop_types::type_alone;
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
    let After { ty, list } = after_item(p, parts.end().into());
    let pieces = p.pieces_of_loop(list);
    let list = Tokens::of(&pieces);
    match open.kind {
        SyntaxKind::L_BRACE => {
            let ty = ty.and_then(|ty| type_of_item(p, ty));
            loop_over_items(start, ty, list, first_read(p, open.start))
        }
        SyntaxKind::L_BRACKET => loop_over_pairs(start, list, PairOf::Map),
        _ => loop_over_pairs(start, list, named),
    }
}

/// A loop over the items of `list`, `Row row of rows`, whose block reads the field that `first` has
/// named. `ty` is their type, where it's written.
fn loop_over_items(
    start: LoopStart,
    ty: Option<String>,
    list: Tokens<'_, '_>,
    first: Option<FirstRead<'_>>,
) -> Arg {
    if list.is_path() && list.before(&[".", "entries"]).is_some() {
        return loop_over_pairs(start, list, PairOf::Map);
    }
    let named = list.is_path().then(|| list.written());
    let list = named.as_deref().unwrap_or("rows");
    let (instead, item) = match ty {
        Some(ty) => {
            let item = one_of_type(&ty, list);
            (start.line_over_each(&ty, &item, list), item)
        }
        None => (start.line_over(list), one_of(list).to_owned()),
    };
    let read = first.map_or_else(|| ".id".to_owned(), |first| first.read);
    let args = [instead, format!("{item}{read}")].map(|code| Arg::Text(code.into()));
    Arg::Note(NoteId::ReadFieldsInTheBlock, args.into())
}

/// The type `written` for an item whose fields are read, as Laros writes it. What's taken apart is
/// never `null`, so a type that allows that is meant without. `None` for one that has to be
/// declared first, or that Laros has no form for.
fn type_of_item(p: &Parser<'_>, written: &str) -> Option<String> {
    let ty = type_alone(p, written, TypeAt::in_laros)?;
    let is_told = !ty.holds_anything && !ty.is_untold && !ty.needs_declaration();
    is_told.then(|| ty.text.strip_suffix('?').unwrap_or(&ty.text).to_owned())
}

/// What a loop has after its item.
#[derive(Debug)]
struct After<'a> {
    /// The type after a `:`, as TypeScript writes one.
    ty: Option<&'a str>,
    /// Where the list stands, or nothing where none is told.
    list: Range<usize>,
}

/// What follows an item that ends at byte `at`: its type, an `of`, an `in` or a `:= range`, and the
/// list.
fn after_item<'a>(p: &mut Parser<'a>, at: usize) -> After<'a> {
    let mut word = code_at(p, at);
    let mut ty = None;
    if word.kind == SyntaxKind::COLON {
        let end = end_of_type(p, word.end);
        if is_word_before_list(p, end.next) {
            ty = Some(p.text()[word.end..end.last].trim());
            word = end.next;
        }
    }
    let list = list_from(p, word);
    After { ty, list }
}

/// Where the list stands after `word`, when that's an `of`, an `in` or the start of a `:= range`.
fn list_from(p: &Parser<'_>, word: Ahead) -> Range<usize> {
    let written = |start: usize, end: usize| &p.text()[start..end];
    let mut start = word.end;
    if word.kind == SyntaxKind::COLON {
        let eq = code_at(p, word.end);
        let range = code_at(p, eq.end);
        if eq.kind != SyntaxKind::EQ || written(range.start, range.end) != "range" {
            return 0..0;
        }
        start = range.end;
    } else if !matches!(written(word.start, word.end), "of" | "in") {
        return 0..0;
    }
    start..end_on_line(p, start)
}
