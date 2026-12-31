//! What an edit does to the summaries of functions, and to the facts of whoever calls them. "`summary` comes out equal when
//! the body's facts changed in nothing a caller reads" (Compiler → 13. The fact engine → Queries, and what an edit
//! rebuilds), and then no caller is looked at again.

use laros_db::graph::summary::summary;
use laros_db::{ItemId, LarosDb, file_items, placed_diagnostics};
use laros_diagnostics::CommandKind;
use laros_graph::print::print_summary;

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries};

const INNER: &str = "lib/inner.lr";
const OTHERS: &str = "lib/others.lr";
const COUNTER: &str = "ui/counter.component.lr";
const FILES: [&str; 3] = [INNER, OTHERS, COUNTER];

/// `outer` and `busy` call `middle`, which calls `inner`. Only `busy` waits, and so does `over`, which calls it.
const PROJECT: [(&str, &str); 3] = [
    (INNER, "function number inner(number n) { return n + 1 }\n"),
    (
        OTHERS,
        "\
import { inner } from \"~/lib/inner\"
function number middle(number n) { return inner(n) * 2 }
function number outer(number n) { return middle(n) }
function number busy(number n) {
  sleep(1s)
  return middle(n)
}
function number over(number n) { return busy(n) }
function number apart(number n) { return n }
",
    ),
    (
        COUNTER,
        "\
component Counter() {
  mut number count = 0
  <button on:click=@{() => count += 1}>One more</button>
  <p>@{count}</p>
}
component Shown() { <div><Counter /></div> }
",
    ),
];

const QUERIES: [&str; 4] = ["body_graph", "body_facts", "summary", "summaries_of_ring"];
/// What runs for a function whose code does something else, and for one that calls such a function.
const CHANGED: &[&str] = &["body_graph", "body_facts", "summary"];
const CALLER: &[&str] = &["body_facts", "summary"];
/// What works out a whole ring of calls, for the first function in it.
const OF_THE_RING: &[&str] = &["summaries_of_ring"];

fn project() -> LarosDb {
    let mut db = LarosDb::with_event_logging();
    for (path, text) in PROJECT {
        db.set_file(fp(path), text);
    }
    assert!(placed_diagnostics(&db, CommandKind::Check).is_empty());
    let _ = summaries(&db);
    db
}

/// The summary of each declaration.
fn summaries(db: &LarosDb) -> Vec<String> {
    let files = FILES.map(|path| db.laros_file(&fp(path)).expect("a Laros file"));
    let trees = files.map(|file| file_items(db, file));
    let items = trees.iter().flat_map(|tree| tree.all_items());
    let texts = items.map(|item| {
        let id = ItemId::new(db, item.key.clone());
        print_summary(&item.key, &summary(db, id))
    });
    texts.collect()
}

/// The declarations that wait, by the first line of their summary.
fn waiting(db: &LarosDb) -> Vec<String> {
    let mut all = summaries(db);
    all.retain(|text| text.contains("Waits"));
    let first = |text: String| text.lines().next().expect("a line").to_owned();
    all.into_iter().map(first).collect()
}

/// Writes `to` for `from` in the file `path`, and asks for every error and every summary again. Gives what ran of
/// [`QUERIES`]. The summaries are those of a project that was written so from the start.
#[track_caller]
fn ran_after(db: &mut LarosDb, path: &str, from: &str, to: &str) -> Vec<(String, String)> {
    let file = db.source_file(&fp(path)).expect("a file of the project");
    let text = file.text(db).to_string();
    assert_eq!(text.matches(from).count(), 1, "`{from}` in {path}");
    forget_executed_queries(db);
    db.set_file(fp(path), text.replace(from, to));
    let errors = placed_diagnostics(db, CommandKind::Check).len();
    assert_eq!(errors, 0, "`{to}`");
    let found = summaries(db);

    let keys = FILES.iter().fold(Keys::files(db, &FILES), |keys, path| {
        keys.items(db, path).graphs(db, path)
    });
    let mut ran = executed_queries(db, &keys);
    ran.retain(|(query, _)| QUERIES.contains(&query.as_str()));

    let mut fresh = LarosDb::default();
    for path in FILES {
        let file = db.source_file(&fp(path)).expect("a file of the project");
        fresh.set_file(fp(path), file.text(db).to_string());
    }
    assert_eq!(found, summaries(&fresh), "`{to}`");
    ran
}

#[test]
fn a_comment_or_another_number_asks_for_no_summary() {
    let mut db = project();
    let comment = "\n<!-- One more. -->\nfunction number inner";
    assert_eq!(
        ran_after(&mut db, INNER, "function number inner", comment),
        []
    );
    let inside = "{\n  <!-- One more. -->\n  return n + 1\n}";
    assert_eq!(ran_after(&mut db, INNER, "{ return n + 1 }", inside), []);
    assert_eq!(
        ran_after(&mut db, INNER, "n + 1", "n + 2"),
        queries(&[("inner", &["body_graph"])])
    );
}

/// "Each caller whose summary already held those elements … stops the climb."
#[test]
fn a_function_that_starts_to_wait_changes_its_callers_up_to_the_first_that_waits_already() {
    let mut db = project();
    let waits = "{\n  sleep(1s)\n  return n + 1\n}";
    let all_the_way = [
        ("middle", CALLER),
        ("outer", CALLER),
        // It waits as before, so `over` isn't asked.
        ("busy", CALLER),
    ];
    let changed: [(&str, &[&str]); 1] = [("inner", CHANGED)];
    let wanted = queries(&[&changed[..], &all_the_way].concat());
    assert_eq!(waiting(&db), ["summary(busy)", "summary(over)"]);
    assert_eq!(ran_after(&mut db, INNER, "{ return n + 1 }", waits), wanted);
    let everyone = ["inner", "middle", "outer", "busy", "over"];
    assert_eq!(
        waiting(&db),
        everyone.map(|name| format!("summary({name})"))
    );

    // And back again.
    assert_eq!(ran_after(&mut db, INNER, "  sleep(1s)\n", ""), wanted);
    assert_eq!(waiting(&db), ["summary(busy)", "summary(over)"]);
}

#[test]
fn a_second_call_that_waits_changes_the_function_and_none_of_its_callers() {
    let mut db = project();
    assert_eq!(
        ran_after(&mut db, OTHERS, "sleep(1s)", "sleep(1s)\n  sleep(2s)"),
        queries(&[("busy", CHANGED)])
    );
}

/// "`summary`: the handler's ops stay in its own body."
#[test]
fn a_new_handler_changes_the_component_and_not_who_shows_it() {
    let mut db = project();
    let button = "<button on:click=@{() => count = 0}>Clear</button>\n  <p>@{count}</p>";
    assert_eq!(
        ran_after(&mut db, COUNTER, "<p>@{count}</p>", button),
        queries(&[("Counter", CHANGED)])
    );
}

/// The functions of the ring are worked out together, once, under the name of `inner`, the first of them. Then each looks
/// up its own summary. Where `middle` does the same as before, `busy`, which calls it, isn't looked at.
#[test]
fn a_call_that_closes_a_ring_gives_each_of_its_functions_what_all_of_them_do() {
    let mut db = project();
    let calls_outer = "return if (n > 9) outer(n - 9) else n + 1 }";
    let import = "import { outer } from \"~/lib/others\"\nfunction number inner";
    let file = PROJECT[0].1.replace("return n + 1 }", calls_outer);
    let closed = file.replace("function number inner", import);
    assert_eq!(
        ran_after(&mut db, INNER, PROJECT[0].1, &closed),
        queries(&[
            ("inner", CHANGED),
            ("inner", OF_THE_RING),
            ("middle", &["summary"]),
            ("outer", &["summary"]),
        ])
    );
    assert_eq!(waiting(&db), ["summary(busy)", "summary(over)"]);

    let waits = "outer(number n) {\n  sleep(1s)\n  return middle(n)\n}";
    assert_eq!(
        ran_after(
            &mut db,
            OTHERS,
            "outer(number n) { return middle(n) }",
            waits
        ),
        queries(&[
            ("outer", CHANGED),
            ("inner", OF_THE_RING),
            ("inner", CALLER),
            ("middle", CALLER),
            ("busy", CALLER),
        ])
    );
    let everyone = ["inner", "middle", "outer", "busy", "over"];
    assert_eq!(
        waiting(&db),
        everyone.map(|name| format!("summary({name})"))
    );

    // The ring opens, and only `outer` waits by itself.
    assert_eq!(
        ran_after(&mut db, INNER, "outer(n - 9)", "n - 9"),
        queries(&[
            ("inner", CHANGED),
            ("middle", CALLER),
            ("outer", CALLER),
            ("busy", CALLER),
        ])
    );
    let the_rest = ["outer", "busy", "over"];
    assert_eq!(
        waiting(&db),
        the_rest.map(|name| format!("summary({name})"))
    );
}
