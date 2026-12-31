//! What an edit does to the graph of a body, and to the check of what its code may do where it runs. The graph comes out
//! equal while "the typed form changed in nothing a node or a link holds: a literal that's no tag argument, a renamed
//! local, markup text" (Compiler → 9. Incremental builds and the 50 ms target → The whole query graph), and then no
//! fact is worked out again. Only the checks of the declaration as a whole run, since they read its body too. After a
//! comment nothing is asked for, since `body` comes out equal (13. The fact engine → Queries, and what an edit rebuilds).

use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::messages::E001;
use laros_diagnostics::{CommandKind, Message, NoSource, NoteId};

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries};

const TEAS: &str = "ui/teas.component.lr";
const CART: &str = "ui/cart.component.lr";

/// `Teas` has a graph for its own body, one for its `effect` and one for its handler.
const TEAS_SRC: &str = "\
component Teas(List<string> names) {
  mut number shown = 3
  effect {
    dom.document.title = \"The first of our teas\"
  }
  <button on:click=@{() => shown += 1}>Up to 9 more</button>
  <p>@{shown} of @{names.length}</p>
}
";
const CART_SRC: &str = "\
component Cart() {
  mut number pieces = 1
  <button on:click=@{() => pieces += 1}>One more</button>
  <p>@{pieces} pieces</p>
}
";

/// The graph of a body and what's worked out from it.
const OF_GRAPHS: [&str; 5] = [
    "body_graph",
    "body_facts",
    "graph_errors",
    "checks_of",
    "graph_diagnostics_for",
];

/// A query that ran, and what for.
type Ran = (String, String);

/// The file of an error, its line and what's wrong.
type Wrong = (String, u32, String);

/// The errors of the project.
fn errors(db: &LarosDb) -> Vec<Wrong> {
    let placed = placed_diagnostics(db, CommandKind::Check).into_iter();
    let each = placed.map(|error| {
        let file = error.file.expect("an error in a file");
        let range = error.range.expect("an error at a place");
        (file.to_string(), range.line, error.message)
    });
    each.collect()
}

fn project(teas: &str) -> LarosDb {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(TEAS), teas);
    db.set_file(fp(CART), CART_SRC);
    db
}

/// Writes `to` for `from` in `Teas`. Gives the queries over graphs that ran again, and the errors, which are the same as
/// if the project had been written so from the start.
fn after(from: &str, to: &str) -> (Vec<Ran>, Vec<Wrong>) {
    let mut db = project(TEAS_SRC);
    assert_eq!(errors(&db), []);
    forget_executed_queries(&db);

    assert_eq!(TEAS_SRC.matches(from).count(), 1, "`{from}`");
    let edited = TEAS_SRC.replace(from, to);
    db.set_file(fp(TEAS), edited.as_str());
    let found = errors(&db);
    let keys = [TEAS, CART]
        .into_iter()
        .fold(Keys::files(&db, &[TEAS, CART]), |keys, path| {
            keys.items(&db, path).graphs(&db, path)
        });
    let mut ran = executed_queries(&db, &keys);
    ran.retain(|(query, _)| OF_GRAPHS.contains(&query.as_str()));
    assert_eq!(found, errors(&project(&edited)), "`{to}`");
    (ran, found)
}

#[test]
fn a_comment_asks_for_no_graph() {
    for (from, to) in [
        ("component", "<!-- What we have today. -->\n\ncomponent"),
        ("    dom.", "    <!-- For the tab. -->\n    dom."),
    ] {
        assert_eq!(after(from, to), (vec![], vec![]), "`{to}`");
    }
}

/// The first is a number in a text of the page, the others in the code of the body, of its handler and of its `effect`.
/// The checks of `Teas` as a whole read its body. They come out equal, so neither the file nor `Cart` is checked again.
#[test]
fn another_number_or_text_checks_only_its_own_component_again() {
    for (from, to) in [
        ("Up to 9 more", "Up to 12 more"),
        ("shown = 3", "shown = 4"),
        ("shown += 1", "shown += 2"),
        ("The first of our teas", "The first 3 teas"),
    ] {
        let (ran, errors) = after(from, to);
        let checked = queries(&[("Teas", &["body_graph", "checks_of"])]);
        assert_eq!(ran, checked, "`{to}`");
        assert_eq!(errors, []);
    }
}

/// Something else that the `effect` does changes the graph, so each body of `Teas` is checked again, and none of `Cart`.
#[test]
fn an_effect_that_does_something_else_is_checked_again_and_no_other_component_is() {
    let title = "dom.document.title = \"The first of our teas\"";
    let (ran, errors) = after(title, "shown = names.length");
    let checked: &[&str] = &["graph_errors"];
    assert_eq!(
        ran,
        queries(&[
            ("Teas", &["body_graph", "body_facts", "checks_of"]),
            ("graph:Teas", checked),
            ("graph:Teas 1", checked),
            ("graph:Teas 2", checked),
            (TEAS, &["graph_diagnostics_for"]),
        ])
    );
    let message = Message::from(E001::Effect {
        who: NoteId::AnEffect,
        does: NoteId::Assigns.with(["shown"]),
    });
    assert_eq!(errors, [(TEAS.to_owned(), 4, message.text(&NoSource))]);
}
