//! What an edit does to the parts of a component and to what each of them depends on (Compiler → 14. Keys and the route
//! graph → Queries, and what an edit rebuilds). "`skeleton_shape` comes out equal when an edit inside a body changes no
//! part, step, use or insertion", and "`part_skeleton` comes out equal when no formula changed either".

use laros_db::graph::skeleton::{part_skeleton, skeleton_shape};
use laros_db::{ItemId, LarosDb, file_items, placed_diagnostics};
use laros_diagnostics::CommandKind;
use laros_graph::skeleton::{print_keys, print_shape};

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries};

const SHOWN: &str = "ui/shown.component.lr";
const SHOWN_SRC: &str = "\
component Shown(string tea, number left) {
  mut number count = 1
  <h1>@{tea}: @{left}</h1>
  <button disabled=@{left == 0} on:click=@{() => count += 1}>Take one</button>
}
component Apart(string word) { <p>@{word}</p> }
";

const QUERIES: [&str; 3] = ["body_graph", "skeleton_shape", "part_skeleton"];

/// An edit in the code of `Shown` makes its parts anew, and nothing of `Apart`.
const SHOWN_AGAIN: &[(&str, &[&str])] = &[("Shown", &QUERIES)];

fn project(text: &str) -> LarosDb {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(SHOWN), text);
    assert_eq!(placed_diagnostics(&db, CommandKind::Check), [], "{text}");
    db
}

/// The parts of both components, and what they depend on.
fn parts(db: &LarosDb) -> (Vec<String>, Vec<String>) {
    let file = db.laros_file(&fp(SHOWN)).expect("a Laros file");
    let items = file_items(db, file);
    let of_each = items.all_items().map(|item| {
        let id = ItemId::new(db, item.key.clone());
        let shape = skeleton_shape(db, id).expect("a component");
        let keys = part_skeleton(db, id).expect("a component");
        (print_shape(&shape), print_keys(&shape, &keys))
    });
    of_each.unzip()
}

/// What an edit left as it was.
#[derive(Debug, PartialEq)]
struct Same {
    parts: bool,
    keys: bool,
}

/// Writes `to` for `from`. Gives the queries that ran again, and what came out as it was. All of it is what a project gives
/// that was written so from the start.
#[track_caller]
fn after(from: &str, to: &str) -> (Vec<(String, String)>, Same) {
    let mut db = project(SHOWN_SRC);
    let before = parts(&db);
    forget_executed_queries(&db);

    assert_eq!(SHOWN_SRC.matches(from).count(), 1, "`{from}`");
    let edited = SHOWN_SRC.replace(from, to);
    db.set_file(fp(SHOWN), edited.as_str());
    let found = parts(&db);
    let mut ran = executed_queries(&db, &Keys::files(&db, &[SHOWN]).items(&db, SHOWN));
    ran.retain(|(query, _)| QUERIES.contains(&query.as_str()));
    assert_eq!(found, parts(&project(&edited)), "`{to}`");
    let same = Same {
        parts: found.0 == before.0,
        keys: found.1 == before.1,
    };
    (ran, same)
}

/// "A comment or a blank line in a component: nothing here."
#[test]
fn a_comment_or_an_empty_line_asks_for_no_part() {
    for (from, to) in [
        ("component Shown", "<!-- One. -->\n\ncomponent Shown"),
        ("  <h1>", "\n  <!-- The name. -->\n  <h1>"),
    ] {
        let same = Same {
            parts: true,
            keys: true,
        };
        assert_eq!(after(from, to), (vec![], same), "`{to}`");
    }
}

/// "A handler added to an element in a component": it says why the part ships, and what it reads joins the part's key. The
/// element was a part already.
#[test]
fn what_a_handler_reads_changes_the_keys_and_no_part() {
    let (ran, same) = after("() => count += 1", "() => log.info(\"Taken\", tea: tea)");
    assert_eq!(
        same,
        Same {
            parts: true,
            keys: false,
        }
    );
    assert_eq!(ran, queries(SHOWN_AGAIN));
}

/// "The skeleton keeps the key formula of each text and each attribute of an element by itself" (What a skeleton holds). The
/// `<h1>` depends on the same two as before, and each of its texts on the other one.
#[test]
fn two_texts_that_change_places_change_the_keys_and_no_part() {
    let (ran, same) = after("@{tea}: @{left}", "@{left}: @{tea}");
    assert_eq!(
        same,
        Same {
            parts: true,
            keys: false,
        }
    );
    assert_eq!(ran, queries(SHOWN_AGAIN));
}

#[test]
fn another_part_changes_both_and_leaves_the_component_beside_it_alone() {
    let (ran, same) = after(
        "  <h1>@{tea}: @{left}</h1>\n",
        "  <h1>@{tea}: @{left}</h1>\n  <p>@{left} left</p>\n",
    );
    assert_eq!(
        same,
        Same {
            parts: false,
            keys: false,
        }
    );
    assert_eq!(ran, queries(SHOWN_AGAIN));
}

/// The text and the number stand in no key.
#[test]
fn another_text_or_number_leaves_the_parts_and_the_keys_as_they_are() {
    for (from, to) in [("Take one", "Take two"), ("count += 1", "count += 2")] {
        let (ran, same) = after(from, to);
        assert_eq!(
            same,
            Same {
                parts: true,
                keys: true,
            },
            "`{to}`"
        );
        assert_eq!(ran, queries(SHOWN_AGAIN));
    }
}
