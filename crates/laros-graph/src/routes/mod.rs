//! The routes of an app: each page with its address and its layouts, from the names of the folders under `routes/`
//! (Compiler → 14. Keys and the route graph → Routes; API reference → 13.3 Files, folders and routes).

mod same_address;

use std::cmp::Ordering;
use std::collections::BTreeMap;

use laros_base::{FilePath, ItemKey, ItemKind};
use laros_diagnostics::Diagnostic;
use laros_hir::{FileKind, RouteSegment, classify_file_kind};

/// A page that an address shows, or that Laros shows in place of one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    /// The page's declaration.
    pub page: ItemKey,
    pub kind: RouteKind,
    /// Its address. For what's shown in place of a page, the folder's: it stands for all the addresses below it too.
    pub address: Box<[RouteSegment]>,
    /// The layouts around it, the outermost first.
    pub layouts: Box<[ItemKey]>,
}

/// What a route's page is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RouteKind {
    /// `page.lr`.
    Page,
    /// `not-found.lr`, for an address that has no page.
    NotFound,
    /// `forbidden.lr`, for a visitor who may not see the page.
    Forbidden,
}

/// Every route of an app, in the order in which they're tried for an address, and the errors of the list as a whole.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouteTable {
    pub routes: Box<[Route]>,
    pub diagnostics: Box<[Diagnostic]>,
}

impl RouteTable {
    /// The table of the pages and layouts in `declared`: the one of each file under `routes/`, sorted by path.
    #[must_use]
    pub fn new(declared: &[ItemKey]) -> Self {
        let of_kind = |kind| declared.iter().filter(move |it| it.kind == kind);
        let folder = |it: &ItemKey| it.file.parent().unwrap_or_default().to_owned();
        let layouts = of_kind(ItemKind::Layout)
            .map(|it| (folder(it), it))
            .collect();
        let mut routes: Vec<Route> = of_kind(ItemKind::Page)
            .filter_map(|page| {
                Some(Route {
                    page: page.clone(),
                    kind: kind_of(&page.file)?,
                    address: RouteSegment::of_file(&page.file).into(),
                    layouts: layouts_of(&page.file, &layouts),
                })
            })
            .collect();
        // The sort keeps two of one address in the order of their paths.
        routes.sort_by(|a, b| by_shape(&a.address, &b.address).then(a.kind.cmp(&b.kind)));
        Self {
            diagnostics: same_address::errors(&routes).into(),
            routes: routes.into(),
        }
    }
}

/// What the page in `file` is for, or `None` if the file isn't one of a route's pages.
fn kind_of(file: &FilePath) -> Option<RouteKind> {
    match classify_file_kind(file).kind {
        FileKind::Page => Some(RouteKind::Page),
        FileKind::NotFound => Some(RouteKind::NotFound),
        FileKind::Forbidden => Some(RouteKind::Forbidden),
        FileKind::Layout
        | FileKind::RouteServer
        | FileKind::Server
        | FileKind::Database
        | FileKind::Client
        | FileKind::Worker
        | FileKind::Component
        | FileKind::Store
        | FileKind::Content
        | FileKind::Test
        | FileKind::Tokens
        | FileKind::Config
        | FileKind::Ordinary
        | FileKind::Ignored => None,
    }
}

/// The ones of `layouts`, by their folder, that are around the page in `file`, the outermost first.
fn layouts_of(file: &FilePath, layouts: &BTreeMap<String, &ItemKey>) -> Box<[ItemKey]> {
    let path = file.as_str();
    let folders = path.match_indices('/').map(|(end, _)| &path[..end]);
    let around = folders.filter_map(|folder| layouts.get(folder));
    around.copied().cloned().collect()
}

/// The order in which two addresses are tried: the first part that differs decides. A plain name comes before one in
/// brackets, and that before `[...path]`. What's in the brackets doesn't count.
fn by_shape(a: &[RouteSegment], b: &[RouteSegment]) -> Ordering {
    a.iter().map(shape).cmp(b.iter().map(shape))
}

/// What of `segment` counts when two addresses are compared.
fn shape(segment: &RouteSegment) -> (u8, &str) {
    match segment {
        RouteSegment::Plain(name) => (0, name.as_str()),
        RouteSegment::Param(_) => (1, ""),
        RouteSegment::TheRest(_) => (2, ""),
    }
}

/// `address` as it's shown to people: `/blog/[slug]`.
fn written(address: &[RouteSegment]) -> String {
    let parts: Vec<String> = address.iter().map(ToString::to_string).collect();
    format!("/{}", parts.join("/"))
}
