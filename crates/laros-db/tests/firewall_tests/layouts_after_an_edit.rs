//! What an edit does to the check of each page in its layouts. It reads the one row of the routes that it's about, and of
//! each layout and page what elements it has, so "a new or moved route" and a reworded text check no other page again
//! (Compiler → 9. Incremental builds and the 50 ms target → The whole query graph, and 20. The parse-back check).

use laros_base::ItemKind;
use laros_db::graph::routes::RouteId;
use laros_db::{ItemId, LarosDb, file_items, placed_diagnostics};
use laros_diagnostics::messages::H003;
use laros_diagnostics::{CommandKind, Message, NoSource};

use crate::{Keys, executed_queries, forget_executed_queries, fp, name_of, queries};

const ROOT: &str = "routes/layout.lr";
const HOME: &str = "routes/page.lr";
const SHOP: &str = "routes/(shop)/layout.lr";
const TEAS: &str = "routes/(shop)/teas/page.lr";
const PRICE: &str = "ui/price.component.lr";
/// A page and a layout that aren't there at first.
const NEWS: &str = "routes/news/page.lr";
const TEAS_LAYOUT: &str = "routes/(shop)/teas/layout.lr";

const PROJECT: [(&str, &str); 5] = [
    (
        ROOT,
        "layout Root(Markup children) {\n  <main>@{children}</main>\n}\n",
    ),
    (HOME, "page Home() {\n  <h1>Tea</h1>\n}\n"),
    (
        SHOP,
        "layout Shop(Markup children) {\n  <section>@{children}</section>\n}\n",
    ),
    (
        TEAS,
        "\
import { Price } from \"~/ui/price.component\"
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
];

/// The queries about a page in its layouts, and the one that puts the project's errors together.
const ABOUT_LAYOUTS: [&str; 3] = ["route_entry", "layout_fit", "project_and_route_diagnostics"];
const ENTRY: &[&str] = &["route_entry"];
const FIT: &[&str] = &["layout_fit"];
const BOTH: &[&str] = &["route_entry", "layout_fit"];
const ERRORS: (&str, &[&str]) = ("", &["project_and_route_diagnostics"]);

/// A query, and the page of the route that it was asked about.
type Ran = (String, String);
/// A file, and what an error in it says.
type Told = (String, String);

fn errors(db: &LarosDb) -> Vec<Told> {
    let placed = placed_diagnostics(db, CommandKind::Check).into_iter();
    let each = placed.map(|error| {
        let file = error.file.expect("an error in a file");
        (file.to_string(), error.message)
    });
    each.collect()
}

/// Names the route of each page of the project by the page.
fn routes(db: &LarosDb) -> Keys {
    let mut keys = Keys::default();
    for path in [HOME, TEAS, NEWS] {
        let Some(file) = db.laros_file(&fp(path)) else {
            continue;
        };
        for item in file_items(db, file).all_items() {
            if item.key.kind == ItemKind::Page {
                let route = RouteId::new(db, ItemId::new(db, item.key.clone()));
                keys.name(&route, &name_of(&item.key));
            }
        }
    }
    keys
}

/// Does `edit` in [`PROJECT`]. Gives which of [`ABOUT_LAYOUTS`] ran again, and the errors.
fn after(edit: impl FnOnce(&mut LarosDb)) -> (Vec<Ran>, Vec<Told>) {
    let mut db = LarosDb::with_event_logging();
    for (path, text) in PROJECT {
        db.set_file(fp(path), text);
    }
    assert_eq!(errors(&db), []);
    forget_executed_queries(&db);
    edit(&mut db);
    let found = errors(&db);
    let mut ran = executed_queries(&db, &routes(&db));
    ran.retain(|(query, _)| ABOUT_LAYOUTS.contains(&query.as_str()));
    (ran, found)
}

/// Writes `to` for `from` in the file `path`.
fn write(db: &mut LarosDb, path: &str, from: &str, to: &str) {
    let file = db.source_file(&fp(path)).expect("a file of the project");
    let text = file.text(db).to_string();
    assert!(text.contains(from), "`{from}` in {path}");
    db.set_file(fp(path), text.replace(from, to));
}

#[test]
fn an_edit_that_changes_nothing_about_what_fits_checks_no_page() {
    let edits = [
        (HOME, "Tea", "Tea for everyone"),
        (HOME, "<h1>", "<h1 class=\"big\">"),
        (HOME, "page", "<!-- What everybody sees first. -->\n\npage"),
        (ROOT, "<main>", "<main class=\"wide\">"),
        // The page, or a component in it, starts with something else that fits just as well.
        (HOME, "h1>", "h2>"),
        (PRICE, "b>", "i>"),
    ];
    for (path, from, to) in edits {
        let ran = after(|db| write(db, path, from, to));
        assert_eq!(ran, (vec![], vec![]), "`{to}` in {path}");
    }
}

#[test]
fn another_element_in_a_layout_checks_the_pages_below_it() {
    let edits: [(&str, &str, &str, &[&str]); 2] = [
        (SHOP, "section>", "article>", &["Teas"]),
        (ROOT, "main>", "div>", &["Home", "Teas"]),
    ];
    for (path, from, to, pages) in edits {
        let checked: Vec<_> = pages.iter().map(|&page| (page, FIT)).collect();
        let ran = after(|db| write(db, path, from, to));
        assert_eq!(ran, (queries(&checked), vec![]), "`{to}` in {path}");
    }
}

#[test]
fn a_layout_that_no_longer_fits_around_its_pages_is_told() {
    let (ran, errors) = after(|db| write(db, ROOT, "main>", "p>"));
    assert_eq!(ran, queries(&[("Home", FIT), ("Teas", FIT), ERRORS]));
    let says = |component: &str, tag: &str| {
        let message = Message::from(H003::ParagraphAroundAUse {
            what: format!("The `<{tag}>` that `{component}` starts with"),
            around: "the `<p>` that `Root` puts it in",
            paragraph: "the `<p>` in `Root`",
            component,
        });
        (ROOT.to_owned(), message.text(&NoSource))
    };
    // They stand at the same `children`, so the first one stands for both.
    assert_eq!(errors, [says("Home", "h1")]);
}

/// "Reading the one row instead is the firewall that keeps a new or moved route from running every other route's" check.
#[test]
fn a_page_that_comes_checks_no_other_page_in_its_layouts() {
    let (ran, errors) = after(|db| {
        db.set_file(fp(NEWS), "page News() {\n  <h1>News</h1>\n}\n");
    });
    let expected = [("Home", ENTRY), ("News", BOTH), ("Teas", ENTRY), ERRORS];
    assert_eq!((ran, errors), (queries(&expected), vec![]));
}

#[test]
fn a_layout_that_comes_checks_only_the_pages_below_it() {
    let (ran, errors) = after(|db| {
        let layout = "layout TeaPages(Markup children) {\n  <div>@{children}</div>\n}\n";
        db.set_file(fp(TEAS_LAYOUT), layout);
    });
    let expected = [("Home", ENTRY), ("Teas", BOTH), ERRORS];
    assert_eq!((ran, errors), (queries(&expected), vec![]));
}
