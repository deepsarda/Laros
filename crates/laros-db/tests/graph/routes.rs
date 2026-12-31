//! The routes of an app: "`route_table()` lists every route from the file list", each with its address, what it's for,
//! and "every layout.lr in its folder and above, outermost first" (Compiler → 14. Keys and the route graph → Routes).
//! And two pages for one address, which "are a build error" (API reference → 13.3 Files, folders and routes).
//! What an edit works out again is in `routes_after_an_edit` of the firewall tests.

use laros_base::{FilePath, ItemKey, Name};
use laros_db::graph::routes::route_table;
use laros_db::{DbLocate, LarosDb, file_items, shown_in_project};
use laros_diagnostics::messages::{F059, F064};
use laros_diagnostics::{Diagnostic, Locate, Message, NoSource};
use laros_graph::routes::{Route, RouteKind};
use laros_hir::RouteSegment;

pub(super) fn path(path: &str) -> FilePath {
    FilePath::new(path).expect("a valid path")
}

/// A project of `files`, by their paths.
pub(super) fn project(files: &[(&str, &str)]) -> LarosDb {
    let mut db = LarosDb::new();
    for &(file, text) in files {
        db.set_file(path(file), text);
    }
    db
}

/// The first declaration of `file`.
fn declared(db: &LarosDb, file: &str) -> ItemKey {
    let file = db.laros_file(&path(file)).expect("a Laros file");
    let first = file_items(db, file).items.first().cloned();
    first.expect("a declaration").key.clone()
}

pub(super) fn plain(name: &str) -> RouteSegment {
    RouteSegment::Plain(Name::new(name))
}

pub(super) fn param(name: &str) -> RouteSegment {
    RouteSegment::Param(Name::new(name))
}

pub(super) fn the_rest(name: &str) -> RouteSegment {
    RouteSegment::TheRest(Name::new(name))
}

/// Two groups, layouts in three folders below each other, and everything else that may stand under `routes/`.
const SHOP: [(&str, &str); 20] = [
    (
        "routes/layout.lr",
        "layout Root(Markup children) { <main>@{children}</main> }",
    ),
    ("routes/page.lr", "page Home() { <h1>Tea</h1> }"),
    (
        "routes/not-found.lr",
        "page NotFound() { <h1>Nothing here</h1> }",
    ),
    (
        "routes/[name]/page.lr",
        "page Member(string name) { <h1>@{name}</h1> }",
    ),
    (
        "routes/[...path]/page.lr",
        "page OldAddress(List<string> path) { <p>@{path.length}</p> }",
    ),
    (
        "routes/(shop)/layout.lr",
        "layout Shop(Markup children) { <div>@{children}</div> }",
    ),
    (
        "routes/(shop)/teas/page.lr",
        "page Teas() { <h1>Our teas</h1> }",
    ),
    (
        "routes/(shop)/teas/[id]/page.lr",
        "page Tea(number id) { <h1>Tea @{id}</h1> }",
    ),
    (
        "routes/(shop)/teas/[id]/not-found.lr",
        "page NoTea(string id) { <h1>No tea @{id}</h1> }",
    ),
    (
        "routes/(shop)/teas/[id]/reviews/page.lr",
        "page Reviews(number id) { <h1>Reviews of @{id}</h1> }",
    ),
    (
        "routes/(shop)/teas/new/page.lr",
        "page NewTeas() { <h1>New teas</h1> }",
    ),
    (
        "routes/(shop)/teas/[...rest]/page.lr",
        "page OldTeas(List<string> rest) { <p>@{rest.length}</p> }",
    ),
    (
        "routes/admin/layout.lr",
        "layout Admin(Markup children) { <div>@{children}</div> }",
    ),
    (
        "routes/admin/forbidden.lr",
        "page AdminsOnly() { <h1>For admins</h1> }",
    ),
    (
        "routes/admin/not-found.lr",
        "page NoAdminPage() { <h1>Nothing here</h1> }",
    ),
    (
        "routes/admin/(people)/users/layout.lr",
        "layout Users(Markup children) { <div>@{children}</div> }",
    ),
    (
        "routes/admin/(people)/users/page.lr",
        "page AllUsers() { <h1>Users</h1> }",
    ),
    // None of these is a route.
    (
        "routes/(shop)/teas/price.component.lr",
        "component Price(number amount) { <b>@{amount}</b> }",
    ),
    (
        "routes/api/health/route.server.lr",
        "@public @get\nfunction Response health(Request req) { return Response(200) }",
    ),
    ("lib/words.lr", "function string word() { return \"tea\" }"),
];

/// What a route of [`SHOP`] is, by the files of its page and its layouts.
type Row<'a> = (&'a str, RouteKind, Vec<RouteSegment>, &'a [&'a str]);

/// "The first segment that differs decides, from the left: a plain name wins over a parameter, and a parameter over a
/// catch-all", and "a group folder adds nothing".
#[test]
fn the_table_has_each_page_with_its_address_and_its_layouts_in_the_order_they_are_tried() {
    use RouteKind::{Forbidden, NotFound, Page};
    const ROOT: &str = "routes/layout.lr";
    const IN_THE_SHOP: &[&str] = &[ROOT, "routes/(shop)/layout.lr"];
    const FOR_ADMINS: &[&str] = &[ROOT, "routes/admin/layout.lr"];
    const OF_USERS: &[&str] = &[
        ROOT,
        "routes/admin/layout.lr",
        "routes/admin/(people)/users/layout.lr",
    ];
    let teas = |rest: &[RouteSegment]| [&[plain("teas")], rest].concat();
    let rows: Vec<Row<'_>> = vec![
        ("routes/page.lr", Page, vec![], &[ROOT]),
        ("routes/not-found.lr", NotFound, vec![], &[ROOT]),
        (
            "routes/admin/not-found.lr",
            NotFound,
            vec![plain("admin")],
            FOR_ADMINS,
        ),
        (
            "routes/admin/forbidden.lr",
            Forbidden,
            vec![plain("admin")],
            FOR_ADMINS,
        ),
        (
            "routes/admin/(people)/users/page.lr",
            Page,
            vec![plain("admin"), plain("users")],
            OF_USERS,
        ),
        ("routes/(shop)/teas/page.lr", Page, teas(&[]), IN_THE_SHOP),
        (
            "routes/(shop)/teas/new/page.lr",
            Page,
            teas(&[plain("new")]),
            IN_THE_SHOP,
        ),
        (
            "routes/(shop)/teas/[id]/page.lr",
            Page,
            teas(&[param("id")]),
            IN_THE_SHOP,
        ),
        (
            "routes/(shop)/teas/[id]/not-found.lr",
            NotFound,
            teas(&[param("id")]),
            IN_THE_SHOP,
        ),
        (
            "routes/(shop)/teas/[id]/reviews/page.lr",
            Page,
            teas(&[param("id"), plain("reviews")]),
            IN_THE_SHOP,
        ),
        (
            "routes/(shop)/teas/[...rest]/page.lr",
            Page,
            teas(&[the_rest("rest")]),
            IN_THE_SHOP,
        ),
        ("routes/[name]/page.lr", Page, vec![param("name")], &[ROOT]),
        (
            "routes/[...path]/page.lr",
            Page,
            vec![the_rest("path")],
            &[ROOT],
        ),
    ];

    let db = project(&SHOP);
    assert!(shown_in_project(&db).is_empty());
    let table = route_table(&db);
    let expected: Vec<Route> = rows
        .into_iter()
        .map(|(page, kind, address, layouts)| Route {
            page: declared(&db, page),
            kind,
            address: address.into(),
            layouts: layouts.iter().map(|it| declared(&db, it)).collect(),
        })
        .collect();
    assert_eq!(table.routes[..], expected);
    assert_eq!(table.diagnostics[..], []);
}

/// So nothing of the table depends on which file was read first.
#[test]
fn the_table_is_the_same_in_whatever_order_the_files_come() {
    let table = route_table(&project(&SHOP));
    let mut files = SHOP;
    files.reverse();
    assert_eq!(route_table(&project(&files)), table);
}

/// An error as a reader sees it: its file, the text that it marks, what's wrong and what to do.
pub(super) type Told = [String; 4];

fn told(db: &LarosDb, errors: &[Diagnostic]) -> Vec<Told> {
    let locate = DbLocate::new(db);
    let each = errors.iter().map(|error| {
        let file = error.anchor.file().expect("an error in a file");
        let text = db
            .source_file(file)
            .expect("a file of the project")
            .text(db);
        let range = locate.range(&error.anchor);
        let marked = range.map_or("", |it| {
            &text[usize::from(it.start())..usize::from(it.end())]
        });
        let (wrong, help) = (error.message.text(&locate), error.message.help(&locate));
        [file.to_string(), marked.to_owned(), wrong, help]
    });
    each.collect()
}

pub(super) fn says(file: &str, marked: &str, message: impl Into<Message>) -> Told {
    let message = message.into();
    let (wrong, help) = (message.text(&NoSource), message.help(&NoSource));
    [file.to_owned(), marked.to_owned(), wrong, help]
}

/// The error at the page `name` in `file`, whose `address` the page in `first` has already.
fn has_a_page(file: &str, name: &str, address: &str, first: &str) -> Told {
    let place = format!("{first}:1");
    says(file, name, F064::Page { address, place })
}

/// Checks that a project whose files are `files` has the errors `expected`, and no other.
#[track_caller]
pub(super) fn assert_errors(files: &[(&str, &str)], expected: &[Told]) {
    let db = project(files);
    assert_eq!(told(&db, &shown_in_project(&db)), expected);
}

/// "Only the URL's shape counts. A group folder adds nothing", so each page behind the first has the error, and each
/// names the first.
#[test]
fn three_pages_for_one_address_are_two_errors_that_name_the_first() {
    let files = [
        ("routes/page.lr", "page Home() { <h1>Tea</h1> }"),
        ("routes/(shop)/page.lr", "page Shop() { <h1>Tea</h1> }"),
        ("routes/(about)/page.lr", "page About() { <h1>Tea</h1> }"),
    ];
    let first = "routes/(about)/page.lr";
    let expected = [
        has_a_page("routes/(shop)/page.lr", "Shop", "/", first),
        has_a_page("routes/page.lr", "Home", "/", first),
    ];
    assert_errors(&files, &expected);
}

/// "A parameter's name and type play no part", in whatever folder of the address it stands.
#[test]
fn two_names_in_brackets_for_one_part_are_one_address() {
    let in_the_middle = [
        (
            "routes/teas/[id]/(app)/edit/page.lr",
            "page EditById(number id) { <h1>@{id}</h1> }",
        ),
        (
            "routes/teas/[slug]/edit/page.lr",
            "page EditBySlug(string slug) { <h1>@{slug}</h1> }",
        ),
    ];
    let message = F064::PageOfOtherNames {
        address: "/teas/[slug]/edit",
        place: "routes/teas/[id]/(app)/edit/page.lr:1",
        other: "[id]",
        own: "[slug]",
    };
    let error = says("routes/teas/[slug]/edit/page.lr", "EditBySlug", message);
    assert_errors(&in_the_middle, &[error]);

    let all_the_rest = [
        (
            "routes/docs/[...path]/page.lr",
            "page Docs(List<string> path) { <p>@{path.length}</p> }",
        ),
        (
            "routes/docs/[...rest]/page.lr",
            "page Rest(List<string> rest) { <p>@{rest.length}</p> }",
        ),
    ];
    let message = F064::PageOfOtherNames {
        address: "/docs/[...rest]",
        place: "routes/docs/[...path]/page.lr:1",
        other: "[...path]",
        own: "[...rest]",
    };
    let error = says("routes/docs/[...rest]/page.lr", "Rest", message);
    assert_errors(&all_the_rest, &[error]);
}

/// "`routes/(app)/not-found.lr` serves the same URLs as `routes/not-found.lr`, and the two can't both exist" (Guide).
/// A `forbidden.lr` is found by its folder, too.
#[test]
fn two_pages_that_stand_in_for_those_of_one_folder_are_an_error() {
    let files = [
        (
            "routes/admin/(people)/forbidden.lr",
            "page NotYours() { <h1>Not yours</h1> }",
        ),
        (
            "routes/admin/forbidden.lr",
            "page AdminsOnly() { <h1>For admins</h1> }",
        ),
        (
            "routes/admin/(people)/not-found.lr",
            "page Nobody() { <h1>Nobody</h1> }",
        ),
        (
            "routes/admin/not-found.lr",
            "page Nothing() { <h1>Nothing here</h1> }",
        ),
    ];
    let error = |name, file| {
        let message = F064::InPlaceOfAPage {
            address: "/admin",
            file,
            place: format!("routes/admin/(people)/{file}:1"),
        };
        says(&format!("routes/admin/{file}"), name, message)
    };
    let expected = [
        error("AdminsOnly", "forbidden.lr"),
        error("Nothing", "not-found.lr"),
    ];
    assert_errors(&files, &expected);
}

/// What's missing in it is its one mistake.
#[test]
fn a_file_without_its_page_is_no_second_page() {
    let files = [
        ("routes/(shop)/page.lr", "page Shop() { <h1>Tea</h1> }"),
        ("routes/page.lr", ""),
    ];
    let (what, example) = ("page", "page Home() { <h1>Hello</h1> }");
    let missing = says("routes/page.lr", "", F059 { what, example });
    assert_errors(&files, &[missing]);
}
