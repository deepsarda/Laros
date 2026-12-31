//! What answers an address: a page, a file in `static/`, a function like one with `@get`, or a redirect. Each address
//! has one answer for each method (API reference → 13.3 Files, folders and routes).

use laros_base::{FilePath, ItemKey, Name};
use laros_diagnostics::{Anchor, Arg, Diagnostic, ItemPart, Message, NoteId, messages::F064};
use laros_hir::{Item, METHODS, RouteSegment};

use super::{Route, RouteKind, by_shape, has_same_shape, kind_of, written};

/// Something that answers an address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub address: Box<[RouteSegment]>,
    pub kind: AnswerKind,
    /// Where it's written, or the file that it is.
    pub at: Anchor,
}

/// What kind of thing answers an address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswerKind {
    /// A file in `static/`.
    File,
    Page(RouteKind),
    /// A function with `method`, like `get`.
    Function {
        name: Name,
        method: Name,
    },
    /// A redirect of the config.
    Redirect,
}

impl AnswerKind {
    /// The order of two for one address: the second one has the error.
    pub(super) const fn rank(&self) -> u8 {
        match self {
            Self::File => 0,
            Self::Page(_) => 1,
            Self::Function { .. } => 2,
            Self::Redirect => 3,
        }
    }
}

impl Answer {
    /// The file `path`, which is in `static/`.
    #[must_use]
    pub fn of_static_file(path: &FilePath) -> Self {
        let names = path.segments().skip(1).map(Name::new);
        Self {
            address: names.map(RouteSegment::Plain).collect(),
            kind: AnswerKind::File,
            at: Anchor::File(path.clone()),
        }
    }

    /// The page that belongs in `file`, which has none.
    pub(super) fn of_unwritten_page(file: &FilePath) -> Option<Self> {
        Some(Self {
            address: RouteSegment::of_file(file).into(),
            kind: AnswerKind::Page(kind_of(file)?),
            at: Anchor::File(file.clone()),
        })
    }

    /// The function `item` of a `route.server.lr`, once for each method that it answers.
    pub fn of_function(item: &Item) -> impl Iterator<Item = Self> {
        let methods = item.attrs.iter();
        let methods = methods.filter(|it| METHODS.contains(&it.as_str()));
        methods.map(|method| Self {
            address: RouteSegment::of_file(&item.key.file).into(),
            kind: AnswerKind::Function {
                name: item.name.clone(),
                method: method.clone(),
            },
            at: name_of(&item.key),
        })
    }

    /// The redirect from `address` that's written at `at`.
    #[must_use]
    pub fn of_redirect(address: &str, at: Anchor) -> Self {
        Self {
            address: RouteSegment::of_address(address).into(),
            kind: AnswerKind::Redirect,
            at,
        }
    }

    pub(super) fn of_page(route: &Route) -> Self {
        Self {
            address: route.address.clone(),
            kind: AnswerKind::Page(route.kind),
            at: name_of(&route.page),
        }
    }
}

fn name_of(item: &ItemKey) -> Anchor {
    Anchor::Item {
        item: item.clone(),
        part: ItemPart::Name,
    }
}

/// Sorts `answers` in the order in which they're tried for an address. Two of one kind keep theirs.
pub(super) fn sort(answers: &mut [Answer]) {
    answers
        .sort_by(|a, b| by_shape(&a.address, &b.address).then(a.kind.rank().cmp(&b.kind.rank())));
}

/// The error at each of `answers`, which are sorted, that has an address which Laros needs or another one has already.
pub(super) fn errors(answers: &[Answer]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for same in answers.chunk_by(|a, b| has_same_shape(&a.address, &b.address)) {
        for (n, answer) in same.iter().enumerate() {
            let first = same[..n].iter().find(|it| both_answer(it, answer));
            let message = needed_by_laros(answer).or_else(|| first.map(|it| already(it, answer)));
            out.extend(message.map(|it| Diagnostic::new(it, answer.at.clone())));
        }
    }
    out
}

/// Whether one request could go to `a` as well as to `b`, which have the same address.
fn both_answer(a: &Answer, b: &Answer) -> bool {
    use AnswerKind::{File, Function, Page, Redirect};
    match (&a.kind, &b.kind) {
        // What's shown in place of a page answers nothing that another kind of thing does.
        (Page(a), Page(b)) => a == b,
        (Page(RouteKind::NotFound | RouteKind::Forbidden), _)
        | (_, Page(RouteKind::NotFound | RouteKind::Forbidden)) => false,
        (Function { method: a, .. }, Function { method: b, .. }) => a == b,
        (Function { method, .. }, File | Page(_)) | (File | Page(_), Function { method, .. }) => {
            method.as_str() == "get"
        }
        (Redirect, _) | (_, Redirect) | (File, File | Page(_)) | (Page(_), File) => true,
    }
}

/// The error for an address that only Laros may answer.
fn needed_by_laros(answer: &Answer) -> Option<Message> {
    let RouteSegment::Plain(first) = answer.address.first()? else {
        return None;
    };
    let is_whole = answer.address.len() == 1;
    let is_needed = first.as_str() == "_laros" || is_whole && first.as_str() == "sw.js";
    is_needed.then(|| {
        F064::Laros {
            address: format!("/{}", first.as_str()),
        }
        .into()
    })
}

/// The error for `second`, whose address `first` has already.
fn already(first: &Answer, second: &Answer) -> Message {
    let (address, place) = (written(&second.address), Arg::At(first.at.clone()));
    let what = match (&first.kind, &second.kind) {
        (AnswerKind::Page(RouteKind::Page), AnswerKind::Page(_)) => {
            return second_page(first, second, address, place);
        }
        (AnswerKind::Page(RouteKind::Page), _) => NoteId::PageFile,
        (AnswerKind::Page(RouteKind::NotFound | RouteKind::Forbidden), _) => {
            let file = first.at.file().map_or("", FilePath::file_name);
            return F064::InPlaceOfAPage {
                address,
                file,
                place,
            }
            .into();
        }
        (AnswerKind::Function { name, .. }, AnswerKind::Function { method, .. }) => {
            return F064::Function {
                method: method.as_str().to_uppercase(),
                address,
                other: name.clone(),
                place,
            }
            .into();
        }
        (AnswerKind::Function { .. }, _) => NoteId::AFunction,
        (AnswerKind::File, _) => NoteId::AFile,
        (AnswerKind::Redirect, _) => NoteId::ARedirect,
    };
    F064::AnythingElse {
        address,
        what,
        place,
    }
    .into()
}

/// [`already`] for two pages. It says why their folders make the same address.
fn second_page(first: &Answer, second: &Answer, address: String, place: Arg) -> Message {
    let mut both = first.address.iter().zip(&second.address);
    match both.find(|(other, own)| other != own) {
        None => F064::Page { address, place }.into(),
        Some((other, own)) => F064::PageOfOtherNames {
            address,
            place,
            other: other.to_string(),
            own: own.to_string(),
        }
        .into(),
    }
}
