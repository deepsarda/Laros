//! The attributes that a declaration can't do without: a mark on each function of `db/`, and the end of a session.

use laros_base::{ItemName, Name};
use laros_diagnostics::messages::{T035, T037};
use laros_diagnostics::{Anchor, BodyNode, Diagnostic, ItemPart, Message};
use laros_hir::{Body, FileKind, Item, classify_file_kind};

use super::lower_ty::signature_body_ref;

/// The attributes of `item` that say what a function does with data, each by its place among all of them.
#[must_use]
pub(crate) fn marks_of(item: &Item) -> Vec<(u32, &Name)> {
    let attrs = (0..).zip(&item.attrs);
    attrs
        .filter(|(_, attr)| matches!(attr.as_str(), "reads" | "writes"))
        .collect()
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
    let function = function.clone();
    let is_of_db = || {
        let file = classify_file_kind(&item.key.file);
        // Elsewhere under `db/`, the file has its error.
        file.kind == FileKind::Database && !file.is_in_a_wrong_folder()
    };
    match marks_of(item)[..] {
        [] if item.key.container.is_none() && is_of_db() => {
            out.push(report(T035::NoMark { function }.into(), ItemPart::Name));
        }
        [(_, first), (at, second), ..] if first != second => {
            let at = ItemPart::Attr(at);
            out.push(report(T035::BothMarks { function }.into(), at));
        }
        [] | [_, ..] => {}
    }
}

/// Checks that a session ends (API reference → 6.3).
pub(super) fn check_session(item: &Item, body: &Body, out: &mut Vec<Diagnostic>) {
    let has_an_end = item.attrs.iter().any(|attr| attr.as_str() == "maxAge");
    // One without its type has its error.
    if let ItemName::Session(session) = &item.key.name
        && let Some(written) = body.signature_types.declared
        && !has_an_end
    {
        let session = session.to_string();
        let at = Anchor::Body {
            body: signature_body_ref(&item.key),
            node: BodyNode::Type(written.into_raw()),
        };
        out.push(Diagnostic::new(T037::SessionWithoutEnd { session }, at));
    }
}
