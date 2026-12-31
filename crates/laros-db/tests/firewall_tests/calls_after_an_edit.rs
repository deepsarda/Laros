//! What an edit does to who calls whom. "Adding a call changes one item's `callees`. `group_of` runs again for each item
//! that gets to it, and comes out equal where the group didn't change" (Compiler → 13. The fact engine → Recursion: bodies
//! that call each other, solved in rounds → Call groups; 9. Incremental builds and the 50 ms target → The whole query
//! graph).

use laros_db::graph::calls::{call_groups, callees, group_of};
use laros_db::{ItemId, LarosDb, file_items, placed_diagnostics};
use laros_diagnostics::CommandKind;

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries};

const A: &str = "lib/a.lr";
const B: &str = "lib/b.lr";
const EVERYONE: [&str; 5] = ["first", "fourth", "rate", "second", "third"];
/// Those whose calls get to `second`, where it calls `rate`, and so on to `first`. `third` calls nothing.
const REACHING_SECOND: [&str; 4] = ["first", "fourth", "rate", "second"];

/// `rate` calls `first`, which calls `second` and `third`. `fourth` calls `second` and `third` too. No ring.
const PROJECT: [(&str, &str); 2] = [
    (
        A,
        "\
import { third } from \"~/lib/b\"
number rate = first(1) * 2
function number first(number n) { return second(n) + third(n) + 1 }
function number second(number n) { return n * 3 }
",
    ),
    (
        B,
        "\
import { second } from \"~/lib/a\"
function number third(number n) { return n + 4 }
function number fourth(number n) { return third(n) + second(n) }
",
    ),
];

const QUERIES: [&str; 5] = [
    "callees",
    "call_groups",
    "group_of",
    "constant_cycles",
    "project_and_route_diagnostics",
];
/// What a ring that opens or closes runs, beside the `callees` of the changed declaration.
const RINGS: (&str, &[&str]) = ("", &["call_groups", "constant_cycles"]);
const ERRORS: (&str, &[&str]) = ("", &["project_and_route_diagnostics"]);

fn project() -> LarosDb {
    let mut db = LarosDb::with_event_logging();
    for (path, text) in PROJECT {
        db.set_file(fp(path), text);
    }
    assert_eq!(errors(&db), []);
    assert_eq!(in_rings(&db), [""; 0]);
    forget_executed_queries(&db);
    db
}

/// Each declaration of the project, by its name.
fn items(db: &LarosDb) -> Vec<(String, ItemId<'_>)> {
    let files = [A, B].map(|path| db.laros_file(&fp(path)).expect("a Laros file"));
    let trees = files.map(|file| file_items(db, file));
    let keys = trees
        .iter()
        .flat_map(|tree| tree.all_items())
        .map(|item| item.key.clone());
    let name = |key: &laros_base::ItemKey| key.name.ident().expect("a name").to_string();
    keys.map(|key| (name(&key), ItemId::new(db, key))).collect()
}

/// The declarations that are in a ring, by their names.
fn in_rings(db: &LarosDb) -> Vec<String> {
    let mut all = items(db);
    all.retain(|&(_, item)| group_of(db, item).is_some());
    let mut names: Vec<String> = all.into_iter().map(|(name, _)| name).collect();
    names.sort();
    names
}

/// Each error of the project: its code, its file and line, and the text, file and line of each step on its way.
fn errors(db: &LarosDb) -> Vec<(String, Vec<String>)> {
    let placed = placed_diagnostics(db, CommandKind::Check).into_iter();
    let each = placed.map(|error| {
        let file = error.file.expect("an error in a file");
        let line = error.range.expect("an error at a place").line;
        let way = error
            .chain
            .iter()
            .map(|it| format!("{} {}:{}", it.text, it.file, it.line));
        (
            format!("{} {file}:{line}", error.code.as_str()),
            way.collect(),
        )
    });
    each.collect()
}

/// Writes `to` for `from` in the file `path`, and asks for everything again. Gives what ran of [`QUERIES`].
fn ran_after(db: &mut LarosDb, path: &str, from: &str, to: &str) -> Vec<(String, String)> {
    let file = db.source_file(&fp(path)).expect("a file of the project");
    let text = file.text(db).to_string();
    assert_eq!(text.matches(from).count(), 1, "`{from}` in {path}");
    db.set_file(fp(path), text.replace(from, to));
    for (_, item) in items(db) {
        let _ = callees(db, item);
    }
    let _ = (call_groups(db), in_rings(db), errors(db));
    let keys = Keys::default().items(db, A).items(db, B);
    let mut ran = executed_queries(db, &keys);
    ran.retain(|(query, _)| QUERIES.contains(&query.as_str()));
    ran
}

/// `callees` of the one declaration, and `more`.
fn callees_of(name: &str, more: &[(&str, &[&str])]) -> Vec<(String, String)> {
    let one: (&str, &[&str]) = (name, &["callees"]);
    queries(&[&[one], more].concat())
}

/// `callees` of the declaration `name`, `group_of` of each of `reaching`, which are those whose calls get to it, and
/// `more`.
fn callees_and_groups(
    name: &str,
    reaching: &[&str],
    more: &[(&str, &[&str])],
) -> Vec<(String, String)> {
    let groups = reaching.iter().map(|&it| (it, &["group_of"][..]));
    callees_of(
        name,
        &groups.chain(more.iter().copied()).collect::<Vec<_>>(),
    )
}

#[test]
fn an_edit_that_calls_nothing_new_leaves_the_rings_alone() {
    let edits = [
        // A number, and one more call of what's called already.
        ("second", "n * 3", "n * 5"),
        ("first", "second(n) +", "second(n) + second(2) +"),
        // A variable of its own.
        (
            "second",
            "{ return n * 3 }",
            "{\n  number by = 3\n  return n * by\n}",
        ),
    ];
    for (name, from, to) in edits {
        let mut db = project();
        assert_eq!(
            ran_after(&mut db, A, from, to),
            callees_of(name, &[]),
            "`{to}`"
        );
    }
    let without_code = [
        (
            "{ return n * 3 }",
            "{\n  <!-- Three each. -->\n  return n * 3\n}",
        ),
        (
            "function number second",
            "\n<!-- Three each. -->\nfunction number second",
        ),
    ];
    for (from, to) in without_code {
        let mut db = project();
        assert_eq!(ran_after(&mut db, A, from, to), [], "`{to}`");
    }
}

/// The rings are those of all declarations there are, so they're looked for when one comes, or gets other parameters.
/// They come out equal, and `group_of` runs for the new one alone. The list of errors is that of all declarations too.
#[test]
fn a_declaration_that_comes_or_takes_something_else_leaves_every_group_equal() {
    let mut db = project();
    let renamed = "second(number all) { return all";
    let other = ran_after(&mut db, A, "second(number n) { return n", renamed);
    assert_eq!(
        other,
        callees_of("second", &[("", &["call_groups"]), ERRORS])
    );

    forget_executed_queries(&db);
    let fifth = "function number fifth() { return second(5) }\nfunction number second";
    let comes = ran_after(&mut db, A, "function number second", fifth);
    let of_it: [(&str, &[&str]); 3] = [("fifth", &["group_of"]), ("", &["call_groups"]), ERRORS];
    assert_eq!(comes, callees_of("fifth", &of_it));
    assert_eq!(in_rings(&db), [""; 0]);
}

/// "`group_of` runs again for each item that gets to it, and comes out equal where the group didn't change."
#[test]
fn a_new_call_changes_the_group_of_no_declaration_outside_the_ring_that_it_closes() {
    let mut db = project();
    let no_ring = ran_after(&mut db, B, "n + 4", "second(n) + 4");
    let reaching_third = ["first", "fourth", "rate", "third"];
    assert_eq!(
        no_ring,
        callees_and_groups("third", &reaching_third, &[("", &["call_groups"])])
    );
    assert_eq!(in_rings(&db), [""; 0]);

    forget_executed_queries(&db);
    let closes = ran_after(&mut db, A, "n * 3", "third(n) * 3");
    assert_eq!(closes, callees_and_groups("second", &EVERYONE, &[RINGS]));
    assert_eq!(in_rings(&db), ["second", "third"]);

    // The ring stays, and nobody calls `fourth`, so no other one looks for its ring.
    forget_executed_queries(&db);
    let beside = ran_after(&mut db, B, "third(n) + second(n)", "third(n)");
    assert_eq!(
        beside,
        callees_and_groups("fourth", &["fourth"], &[("", &["call_groups"])])
    );
    assert_eq!(in_rings(&db), ["second", "third"]);

    forget_executed_queries(&db);
    let opens = ran_after(&mut db, B, "second(n) + 4", "n + 4");
    assert_eq!(opens, callees_and_groups("third", &EVERYONE, &[RINGS]));
    assert_eq!(in_rings(&db), [""; 0]);
}

/// "Add a blank line above", and "the message moves down a line with its code", while nothing that holds the error runs
/// again (Compiler → Diagnostics → How an anchor survives an edit). That goes for each line of its way too.
#[test]
fn the_error_of_a_constant_that_needs_itself_moves_with_each_place_on_its_way() {
    let mut db = project();
    let closes = ran_after(&mut db, A, "n * 3", "n * rate");
    let all = callees_and_groups("second", &REACHING_SECOND, &[RINGS, ERRORS]);
    assert_eq!(closes, all);
    assert_eq!(in_rings(&db), ["first", "rate", "second"]);
    let error = |rate: u32, first: u32, second: u32| {
        let way = [
            format!("first(1) {A}:{rate}"),
            format!("second(n) {A}:{first}"),
            format!("rate {A}:{second}"),
        ];
        [(format!("F067 {A}:{rate}"), way.to_vec())]
    };
    assert_eq!(errors(&db), error(2, 3, 4));

    forget_executed_queries(&db);
    let between = ran_after(
        &mut db,
        A,
        "function number second",
        "\nfunction number second",
    );
    assert_eq!(between, []);
    assert_eq!(errors(&db), error(2, 3, 5));
    let above = ran_after(
        &mut db,
        A,
        "number rate",
        "<!-- For everybody. -->\nnumber rate",
    );
    assert_eq!(above, []);
    assert_eq!(errors(&db), error(3, 4, 6));

    // A number on the way: the way is looked for again, and it's the same.
    let on_the_way = ran_after(&mut db, A, "+ 1", "+ 2");
    assert_eq!(
        on_the_way,
        callees_of("first", &[("", &["constant_cycles"])])
    );
    assert_eq!(errors(&db), error(3, 4, 6));

    forget_executed_queries(&db);
    let opens = ran_after(&mut db, A, "n * rate", "n * 3");
    assert_eq!(opens, all);
    assert_eq!(errors(&db), []);
}
