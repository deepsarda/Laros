//! Two pages for one address (API reference → 13.3 Files, folders and routes: "Every URL has one answer").

use std::cmp::Ordering;

use laros_diagnostics::{Anchor, Arg, Diagnostic, ItemPart, Message, messages::F064};

use super::{Route, RouteKind, by_shape, written};

/// The error at each page of `routes`, which are sorted, whose address has one of its kind already.
pub(super) fn errors(routes: &[Route]) -> Vec<Diagnostic> {
    let is_same = |a: &Route, b: &Route| {
        a.kind == b.kind && by_shape(&a.address, &b.address) == Ordering::Equal
    };
    let mut out = Vec::new();
    for same in routes.chunk_by(is_same) {
        if let [first, others @ ..] = same {
            out.extend(others.iter().map(|it| error(first, it)));
        }
    }
    out
}

/// The error at `second`, where `first` has its address already.
fn error(first: &Route, second: &Route) -> Diagnostic {
    let page = |route: &Route| Anchor::Item {
        item: route.page.clone(),
        part: ItemPart::Name,
    };
    let (address, place) = (written(&second.address), Arg::At(page(first)));
    let both = || first.address.iter().zip(&second.address);
    let message: Message = match (second.kind, both().find(|(other, own)| other != own)) {
        (RouteKind::Page, None) => F064::Page { address, place }.into(),
        (RouteKind::Page, Some((other, own))) => F064::PageOfOtherNames {
            address,
            place,
            other: other.to_string(),
            own: own.to_string(),
        }
        .into(),
        (RouteKind::NotFound | RouteKind::Forbidden, _) => F064::InPlaceOfAPage {
            address,
            file: second.page.file.file_name(),
            place,
        }
        .into(),
    };
    Diagnostic::new(message, page(second))
}
