//! What answers each address of an app. "Every URL has one answer for each method, known when you build", and "two
//! things that answer one URL with one method are a build error, whatever they are" (API reference → 13.3 Files,
//! folders and routes). Two pages for one address are in `routes`.

use laros_base::Name;
use laros_db::graph::routes::route_table;
use laros_db::{DbLocate, LarosDb, shown_in_project};
use laros_diagnostics::messages::{F064, F065};
use laros_diagnostics::{Locate, NoteId};
use laros_graph::routes::{Answer, AnswerKind, RouteKind};
use laros_hir::RouteSegment;

use crate::routes::{Told, assert_errors, param, plain, project, says, the_rest};

const PAGE: &str = "page Orders() { <h1>Orders</h1> }";

const FEED: &str = "@public @get\nfunction Response feed(Request req) { return Response(200) }";

const CREATE: &str =
    "@public @post\nfunction Response create(Request req) { return Response(201) }";

/// An answer: its address, its kind, its file and the text that it stands at.
type Row = (Vec<RouteSegment>, AnswerKind, String, String);

fn row(db: &LarosDb, answer: &Answer) -> Row {
    let file = answer.at.file().expect("an answer in a file");
    let text = db
        .source_file(file)
        .expect("a file of the project")
        .text(db);
    let range = DbLocate::new(db).range(&answer.at);
    let marked = range.map_or("", |it| {
        &text[usize::from(it.start())..usize::from(it.end())]
    });
    let (address, kind) = (answer.address.to_vec(), answer.kind.clone());
    (address, kind, file.to_string(), marked.to_owned())
}

/// Pages, functions, files and redirects stand in the order in which an address is matched: "a plain name wins over a
/// parameter, and a parameter over a catch-all. A file in `static/` counts as a plain name, and a redirect's pattern is
/// compared like a page's folders."
#[test]
fn each_page_file_function_and_redirect_answers_its_address() {
    const ORDERS: &str = "routes/orders/route.server.lr";
    const CONFIG: &str = "app.config.lr";
    let functions = "\
@public @post
function Response create(Request req) { return Response(status()) }

function number status() { return 201 }

@public @delete
function Response clear(Request req) { return Response(204) }
";
    let config = "\
config {
  redirects {
    \"/old/[...path]\": \"/orders\"
    \"/old/[id]\": \"/orders\"
    \"/basket\": \"/orders\"
  }
}
";
    let db = project(&[
        ("routes/page.lr", "page Home() { <h1>Tea</h1> }"),
        ("routes/(shop)/orders/page.lr", PAGE),
        (ORDERS, functions),
        ("routes/orders/[id]/route.server.lr", FEED),
        ("static/logo.svg", "<svg></svg>"),
        ("static/files/terms.txt", "Be kind."),
        (CONFIG, config),
    ]);
    assert!(shown_in_project(&db).is_empty());

    let page = || AnswerKind::Page(RouteKind::Page);
    let function = |name, method| AnswerKind::Function {
        name: Name::new(name),
        method: Name::new(method),
    };
    let redirect = |address, marked| (address, AnswerKind::Redirect, CONFIG, marked);
    let file = |address, file| (address, AnswerKind::File, file, "");
    let orders = || vec![plain("orders")];
    let expected = [
        (vec![], page(), "routes/page.lr", "Home"),
        redirect(vec![plain("basket")], "\"/basket\""),
        file(
            vec![plain("files"), plain("terms.txt")],
            "static/files/terms.txt",
        ),
        file(vec![plain("logo.svg")], "static/logo.svg"),
        redirect(vec![plain("old"), param("id")], "\"/old/[id]\""),
        redirect(vec![plain("old"), the_rest("path")], "\"/old/[...path]\""),
        (orders(), page(), "routes/(shop)/orders/page.lr", "Orders"),
        (orders(), function("create", "post"), ORDERS, "create"),
        (orders(), function("clear", "delete"), ORDERS, "clear"),
        (
            vec![plain("orders"), param("id")],
            function("feed", "get"),
            "routes/orders/[id]/route.server.lr",
            "feed",
        ),
    ];
    let expected = expected
        .map(|(address, kind, file, marked)| (address, kind, file.to_owned(), marked.to_owned()));
    let table = route_table(&db);
    let rows: Vec<Row> = table.answers.iter().map(|it| row(&db, it)).collect();
    assert_eq!(rows, expected);
}

/// The error at `marked` in `file`, whose `address` has an answer already: `what`, which is at `place`.
fn has(file: &str, marked: &str, address: &str, what: NoteId, place: &str) -> Told {
    let message = F064::AnythingElse {
        address,
        what,
        place,
    };
    says(file, marked, message)
}

fn redirects(all: &str) -> String {
    format!("config {{ redirects {{ {all} }} }}")
}

/// A file in `static/` answers `GET`, like a function with `@get`, and "a redirect's pattern" answers "every method".
#[test]
fn a_file_a_function_and_a_redirect_for_one_address_are_errors() {
    let (feed, file) = ("routes/feed.xml/route.server.lr", "static/feed.xml");
    let error = has(feed, "feed", "/feed.xml", NoteId::AFile, file);
    assert_errors(&[(file, "<rss></rss>"), (feed, FEED)], &[error]);

    let (config, home) = (
        "app.config.lr",
        ("routes/page.lr", "page Home() { <h1>Tea</h1> }"),
    );
    let place = "routes/orders/route.server.lr:2";
    let error = has(config, "\"/orders\"", "/orders", NoteId::AFunction, place);
    let text = redirects("\"/orders\": \"/\"");
    let files = [
        home,
        ("routes/orders/route.server.lr", CREATE),
        (config, &text),
    ];
    assert_errors(&files, &[error]);

    let (marked, place) = ("\"/old/[slug]\"", "app.config.lr:1");
    let error = has(config, marked, "/old/[slug]", NoteId::ARedirect, place);
    let text = redirects("\"/old/[id]\": \"/\", \"/old/[slug]\": \"/\"");
    assert_errors(&[home, (config, &text)], &[error]);
}

/// "`/sw.js` and every address under `/_laros/`" are "the runtime's, and never give way".
#[test]
fn an_address_that_laros_needs_is_an_error_for_a_page_and_for_a_file() {
    let needs = |file, marked, address| says(file, marked, F064::Laros { address });
    let (page, file) = ("routes/_laros/orders/page.lr", "static/sw.js");
    let expected = [needs(page, "Orders", "/_laros"), needs(file, "", "/sw.js")];
    assert_errors(&[(page, PAGE), (file, "")], &expected);
}

/// "So a `@post` handler may share a page's URL." A file is more exact than a name in brackets, and an address inside
/// that of a redirect is another one. Only `/sw.js` itself is the one that Laros needs.
#[test]
fn what_looks_like_one_address_and_is_two_has_no_error() {
    let member = "page Member(string name) { <h1>@{name}</h1> }";
    let config = redirects("\"/old\": \"/orders\"");
    let files = [
        ("routes/orders/page.lr", PAGE),
        ("routes/orders/route.server.lr", CREATE),
        ("routes/[name]/page.lr", member),
        ("static/words.txt", "Hello."),
        ("static/games/sw.js", ""),
        ("app.config.lr", &config),
        ("routes/old/tea/page.lr", "page Tea() { <h1>Tea</h1> }"),
    ];
    assert_errors(&files, &[]);
}

/// "A catch-all takes every segment that's left", so nothing answers for a folder inside it. A group adds nothing to an
/// address, and a component has none.
#[test]
fn each_file_of_a_route_behind_a_catch_all_is_an_error() {
    const DOCS: &str = "page Docs(List<string> path) { <p>@{path.length}</p> }";
    let unreachable = |file, folder, beside| {
        let name = "path";
        let message = F065 {
            name,
            folder,
            file: beside,
        };
        says(file, "", message)
    };
    let files = [
        ("routes/docs/[...path]/(all)/page.lr", DOCS),
        (
            "routes/docs/[...path]/parts/title.component.lr",
            "component Title() { <h1>Docs</h1> }",
        ),
        ("routes/docs/[...path]/edit/route.server.lr", CREATE),
        (
            "routes/docs/[...path]/(all)/edit/layout.lr",
            "layout Edit(Markup children) { <main>@{children}</main> }",
        ),
    ];
    let expected = [
        unreachable(
            "routes/docs/[...path]/(all)/edit/layout.lr",
            "edit",
            "routes/docs/(all)/edit/layout.lr",
        ),
        unreachable(
            "routes/docs/[...path]/edit/route.server.lr",
            "edit",
            "routes/docs/edit/route.server.lr",
        ),
    ];
    assert_errors(&files, &expected);
}
