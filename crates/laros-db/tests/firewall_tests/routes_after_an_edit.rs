//! What an edit does to the list of the app's routes. It's made "from the file list, with no body read" (Compiler → 14.
//! Keys and the route graph → Routes), and comes out equal while "no route and no claim on a URL came or went" (9.
//! Incremental builds and the 50 ms target → The whole query graph).

use laros_db::graph::routes::route_table;
use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::messages::F064;
use laros_diagnostics::{CommandKind, Message, NoSource};

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries};

const HOME: &str = "routes/page.lr";
const LAYOUT: &str = "routes/(shop)/layout.lr";
const TEAS: &str = "routes/(shop)/teas/page.lr";
const PRICE: &str = "routes/(shop)/teas/price.component.lr";
const ORDERS: &str = "routes/orders/route.server.lr";
const CONFIG: &str = "app.config.lr";

const PROJECT: [(&str, &str); 6] = [
    (HOME, "page Home() {\n  <h1>Tea</h1>\n}\n"),
    (
        LAYOUT,
        "layout Shop(Markup children) {\n  <main>@{children}</main>\n}\n",
    ),
    (
        TEAS,
        "\
import { Price } from \"./price.component\"
page Teas() {
  <h1>Our teas</h1>
  <Price amount=@{3} />
}
",
    ),
    (
        PRICE,
        "component Price(number amount) {\n  <b>@{amount}</b>\n}\n",
    ),
    (
        ORDERS,
        "@public @post\nfunction Response create(Request req) {\n  return Response(201)\n}\n",
    ),
    (
        CONFIG,
        "config {\n  redirects {\n    \"/tea\": \"/teas\"\n  }\n}\n",
    ),
];

/// What gives the routes and their errors. Each list of files is the one of its folder.
const FILES: [(&str, &[&str]); 2] = [("routes/", &["files_in"]), ("static/", &["files_in"])];
const ROUTES: (&str, &[&str]) = ("", &["route_table"]);
const ERRORS: (&str, &[&str]) = ("", &["project_and_route_diagnostics"]);

/// The pages of the project's routes, in their order.
fn pages(db: &LarosDb) -> Vec<String> {
    let table = route_table(db);
    let each = table.routes.iter().map(|it| it.page.file.to_string());
    each.collect()
}

/// The errors of the project: the file, the line and what's wrong.
fn errors(db: &LarosDb) -> Vec<(String, u32, String)> {
    let placed = placed_diagnostics(db, CommandKind::Check).into_iter();
    let each = placed.map(|error| {
        let file = error.file.expect("an error in a file");
        let range = error.range.expect("an error at a place");
        (file.to_string(), range.line, error.message)
    });
    each.collect()
}

fn project() -> LarosDb {
    let mut db = LarosDb::with_event_logging();
    for (path, text) in PROJECT {
        db.set_file(fp(path), text);
    }
    assert_eq!(errors(&db), []);
    assert_eq!(pages(&db), [HOME, TEAS]);
    forget_executed_queries(&db);
    db
}

/// [`FILES`], [`ROUTES`] and [`ERRORS`].
fn all_of_them() -> Vec<(String, String)> {
    queries(&[FILES[0], FILES[1], ROUTES, ERRORS])
}

/// Does `edit`, and asks for the errors and the routes again. Gives what ran of [`all_of_them`].
fn ran_after(db: &mut LarosDb, edit: impl FnOnce(&mut LarosDb)) -> Vec<(String, String)> {
    edit(db);
    let _ = (errors(db), route_table(db));
    let keys = Keys::default().folder(db, "routes").folder(db, "static");
    let mut ran = executed_queries(db, &keys);
    ran.retain(|it| all_of_them().contains(it));
    ran
}

/// Writes `to` for `from` in the file `path`.
fn write(db: &mut LarosDb, path: &str, from: &str, to: &str) {
    let file = db.source_file(&fp(path)).expect("a file of the project");
    let text = file.text(db).to_string();
    assert_eq!(text.matches(from).count(), 1, "`{from}` in {path}");
    db.set_file(fp(path), text.replace(from, to));
}

#[test]
fn a_change_inside_a_page_a_component_or_a_function_works_out_no_route_again() {
    let edits = [
        // The text of a page, and a comment and an empty line above it.
        (HOME, "Tea", "Tea for everyone"),
        (HOME, "page", "<!-- What everybody sees first. -->\n\npage"),
        (TEAS, "@{3}", "@{4}"),
        // What's after the `?` of the address isn't a part of it.
        (HOME, "Home() {", "Home() {\n  url mut string q = \"\""),
        (LAYOUT, "<main>", "<header>Tea</header><main>"),
        (PRICE, "<b>", "<b class=\"price\">"),
        // What a function answers, and a comment above the redirects.
        (ORDERS, "Response(201)", "Response(204)"),
        (CONFIG, "config", "<!-- What moved. -->\nconfig"),
        // Where a redirect leads says nothing about what answers its own address.
        (CONFIG, "\"/teas\"", "\"/\""),
    ];
    for (path, from, to) in edits {
        let mut db = project();
        let ran = ran_after(&mut db, |db| write(db, path, from, to));
        assert_eq!(ran, [], "`{to}` in {path}");
        assert_eq!(pages(&db), [HOME, TEAS]);
    }
}

/// "So a new component in `components/` runs no `route_table`", nor does any other file that isn't under `routes/`. The
/// errors are put together again, since the file may have some.
#[test]
fn a_new_file_beside_the_routes_works_out_no_route_again() {
    let files = [
        (
            "lib/words.lr",
            "function string word() { return \"tea\" }\n",
        ),
        ("ui/logo.component.lr", "component Logo() { <b>Tea</b> }\n"),
    ];
    for (path, text) in files {
        let mut db = project();
        let ran = ran_after(&mut db, |db| {
            db.set_file(fp(path), text);
        });
        assert_eq!(ran, queries(&[FILES[0], FILES[1], ERRORS]), "{path}");
        assert_eq!(pages(&db), [HOME, TEAS]);
    }
}

/// The list of files under `routes/` changes, or what one of them declares. The routes come out equal, so nothing runs
/// because of them. The errors are put together again for a new file, wherever it is, and for a new declaration.
#[test]
fn what_stands_beside_the_pages_leaves_the_routes_equal() {
    let mut db = project();
    let a_component = ran_after(&mut db, |db| {
        let logo = "component Logo() { <b>Tea</b> }\n";
        db.set_file(fp("routes/logo.component.lr"), logo);
    });
    assert_eq!(a_component, all_of_them());
    assert_eq!(pages(&db), [HOME, TEAS]);

    let above = "function string tea() { return \"tea\" }\npage";
    let a_function = ran_after(&mut db, |db| write(db, HOME, "page", above));
    assert_eq!(a_function, queries(&[ROUTES, ERRORS]));
    assert_eq!(pages(&db), [HOME, TEAS]);
}

/// "Two things that answer one URL with one method are a build error", so each of them is a part of the list.
#[test]
fn a_function_a_file_and_a_redirect_that_come_work_out_the_routes_again() {
    let mut db = project();
    let get = "@public @get\nfunction Response all(Request req) { return Response(200) }\n\n@public @post";
    let a_function = ran_after(&mut db, |db| write(db, ORDERS, "@public @post", get));
    assert_eq!(a_function, queries(&[ROUTES, ERRORS]));

    let a_file = ran_after(&mut db, |db| {
        db.set_file(fp("static/logo.svg"), "<svg></svg>");
    });
    assert_eq!(a_file, all_of_them());

    let a_redirect = ran_after(&mut db, |db| write(db, CONFIG, "/tea\"", "/old-teas\""));
    assert_eq!(a_redirect, queries(&[ROUTES, ERRORS]));
    assert_eq!(errors(&db), []);
}

#[test]
fn a_page_that_comes_goes_moves_or_is_called_something_else_works_out_the_routes_again() {
    let mut db = project();
    let news = "routes/news/page.lr";
    let comes = ran_after(&mut db, |db| {
        db.set_file(fp(news), "page News() { <h1>News</h1> }\n");
    });
    assert_eq!(comes, all_of_them());
    assert_eq!(pages(&db), [HOME, news, TEAS]);

    let goes = ran_after(&mut db, |db| assert!(db.remove_file(&fp(news))));
    assert_eq!(goes, all_of_them());
    assert_eq!(pages(&db), [HOME, TEAS]);

    let about = "routes/about/page.lr";
    let moves = ran_after(&mut db, |db| {
        let text = PROJECT[0].1;
        assert!(db.remove_file(&fp(HOME)));
        db.set_file(fp(about), text);
    });
    assert_eq!(moves, all_of_them());
    assert_eq!(pages(&db), [about, TEAS]);

    // No file came or went, and the route is another one, since its page's name is what it's known by.
    let renamed = ran_after(&mut db, |db| write(db, about, "Home", "About"));
    assert_eq!(renamed, queries(&[ROUTES, ERRORS]));
    assert_eq!(pages(&db), [about, TEAS]);
}

/// The error at a second page for `/teas`, on `line` of its file, where the first is on `line_of_first`.
fn second_page(line: u32, line_of_first: u32) -> (String, u32, String) {
    let error: Message = F064::Page {
        address: "/teas",
        place: format!("{TEAS}:{line_of_first}"),
    }
    .into();
    (String::from(SECOND), line, error.text(&NoSource))
}

const SECOND: &str = "routes/teas/page.lr";

/// "Add a blank line above", and "the message moves down a line with its code", while nothing that holds the error runs
/// again (Compiler → Diagnostics → How an anchor survives an edit).
#[test]
fn the_error_at_a_second_page_moves_with_both_pages_and_goes_with_one_of_them() {
    let mut db = project();
    let twice = ran_after(&mut db, |db| {
        db.set_file(fp(SECOND), "page AllTeas() { <h1>Teas</h1> }\n");
    });
    assert_eq!(twice, all_of_them());
    assert_eq!(errors(&db), [second_page(1, 2)]);

    let above = "<!-- For everybody. -->\npage";
    let moves = ran_after(&mut db, |db| write(db, SECOND, "page", above));
    assert_eq!(moves, []);
    assert_eq!(errors(&db), [second_page(2, 2)]);
    let first_moves = ran_after(&mut db, |db| write(db, TEAS, "page", above));
    assert_eq!(first_moves, []);
    assert_eq!(errors(&db), [second_page(2, 3)]);

    let goes = ran_after(&mut db, |db| assert!(db.remove_file(&fp(TEAS))));
    assert_eq!(goes, all_of_them());
    assert_eq!(errors(&db), []);
}
