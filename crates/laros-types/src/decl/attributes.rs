//! The attributes that a declaration can't do without: a mark on each function of `db/`.

use laros_base::Name;
use laros_diagnostics::messages::T035;
use laros_diagnostics::{Anchor, Diagnostic, ItemPart, Message};
use laros_hir::{FileKind, Item, classify_file_kind};

/// Whether `attr` says what a function does with data.
#[must_use]
pub(crate) fn is_mark(attr: &Name) -> bool {
    matches!(attr.as_str(), "reads" | "writes")
}

/// Checks that a function of `db/` says whether it reads or writes, and that none says both (The Guide → Writing
/// data).
pub(super) fn check_marks(item: &Item, out: &mut Vec<Diagnostic>) {
    let Some(function) = item.key.name.ident() else {
        return;
    };
    let report = |message: Message, part| {
        let item = item.key.clone();
        Diagnostic::new(message, Anchor::Item { item, part })
    };
    let marks: Vec<usize> = (0..)
        .zip(&item.attrs)
        .filter_map(|(n, attr)| is_mark(attr).then_some(n))
        .collect();
    let function = function.clone();
    let is_of_db = || {
        let file = classify_file_kind(&item.key.file);
        // Elsewhere under `db/`, the file has its error.
        file.kind == FileKind::Database && !file.is_in_a_wrong_folder()
    };
    match marks[..] {
        [] if item.key.container.is_none() && is_of_db() => {
            out.push(report(T035::NoMark { function }.into(), ItemPart::Name));
        }
        [first, second, ..] if item.attrs[first] != item.attrs[second] => {
            let at = ItemPart::Attr(second as u32);
            out.push(report(T035::BothMarks { function }.into(), at));
        }
        [] | [_, ..] => {}
    }
}
