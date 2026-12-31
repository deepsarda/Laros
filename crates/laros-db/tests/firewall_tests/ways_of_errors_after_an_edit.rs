//! An error in one file whose way goes through a function of another one: `later()` in a handler, with `sleep(1s)` in
//! `later` (Compiler → 12. Diagnostics → Chains). An edit there runs only what it changes, and the way under the error is
//! always that of the text as it stands.

use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::{CommandKind, render_terminal};

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries};

const WAITS: &str = "lib/waits.lr";
const SHOWN: &str = "ui/shown.component.lr";
const WAITS_SRC: &str = "\
function void later() {
  sleep(1s)
}
function void twice() { later() }
";
const SHOWN_SRC: &str = "\
import { twice } from \"~/lib/waits\"
component Shown() { <button on:click=@{() => twice()}>Go</button> }
component Apart() { <p>Tea</p> }
";

/// What looks for errors and for the way of one.
const QUERIES: [&str; 4] = ["body_graph", "body_facts", "summary", "graph_errors"];

fn project(waits: &str) -> LarosDb {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(WAITS), waits);
    db.set_file(fp(SHOWN), SHOWN_SRC);
    db
}

fn printed(db: &LarosDb) -> String {
    render_terminal(&placed_diagnostics(db, CommandKind::Check))
}

/// Writes `to` for `from` in the file with `later`. Gives the queries that ran again, and the errors as they're printed,
/// which are those of a project that was written so from the start.
#[track_caller]
fn after(from: &str, to: &str) -> (Vec<(String, String)>, String) {
    let mut db = project(WAITS_SRC);
    assert!(printed(&db).contains("in `later` (lib/waits.lr:2)"));
    forget_executed_queries(&db);
    assert_eq!(WAITS_SRC.matches(from).count(), 1, "`{from}`");
    let edited = WAITS_SRC.replace(from, to);
    db.set_file(fp(WAITS), edited.as_str());
    let found = printed(&db);

    let files = [WAITS, SHOWN];
    let keys = Keys::files(&db, &files);
    let keys = files
        .iter()
        .fold(keys, |keys, path| keys.items(&db, path).graphs(&db, path));
    let mut ran = executed_queries(&db, &keys);
    ran.retain(|(query, _)| QUERIES.contains(&query.as_str()));
    assert_eq!(found, printed(&project(&edited)), "`{to}`");
    (ran, found)
}

/// The two lines of the way that stand in the edited file.
fn way(printed: &str) -> Vec<String> {
    let lines = printed
        .lines()
        .filter(|line| line.contains("(lib/waits.lr:"));
    let words = lines.map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "));
    words.collect()
}

#[test]
fn a_comment_above_the_function_moves_the_way_and_runs_no_check() {
    let (ran, printed) = after(
        "function void later",
        "<!-- One. -->\n\nfunction void later",
    );
    assert_eq!(ran, []);
    let moved = [
        "sleep(1s) in `later` (lib/waits.lr:4)",
        "→ later() in `twice` (lib/waits.lr:6)",
    ];
    assert_eq!(way(&printed), moved);
}

#[test]
fn another_time_to_wait_shows_in_the_way_and_runs_no_check() {
    let (ran, printed) = after("sleep(1s)", "sleep(2s)");
    assert_eq!(ran, queries(&[("later", &["body_graph"])]));
    let changed = [
        "sleep(2s) in `later` (lib/waits.lr:2)",
        "→ later() in `twice` (lib/waits.lr:4)",
    ];
    assert_eq!(way(&printed), changed);
}

/// `Apart` calls none of them, so nothing about it runs.
#[test]
fn a_function_that_no_longer_waits_takes_the_error_with_it() {
    let (ran, printed) = after("  sleep(1s)\n", "");
    assert_eq!(printed, "");
    let of_a_function: &[&str] = &["body_facts", "summary"];
    let wanted = [
        ("later", &["body_graph"][..]),
        ("later", of_a_function),
        ("twice", of_a_function),
        ("Shown", &["body_facts"]),
        ("graph:later", &["graph_errors"]),
        ("graph:twice", &["graph_errors"]),
        ("graph:Shown", &["graph_errors"]),
        ("graph:Shown 1", &["graph_errors"]),
    ];
    assert_eq!(ran, queries(&wanted));
}
