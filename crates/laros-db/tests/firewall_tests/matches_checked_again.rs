//! Which edits run `match_report` of a body again, and which stop before it. A `match` is checked again when its own
//! body changed what it reads, or a declaration whose cases it names (Compiler → 9. Incremental builds and the 50 ms
//! target → Every kind of edit, and where it stops, and 11. Type checking → Queries, and what an edit rebuilds).
//!
//! The rows list `infer` and `match_report` alone. What else runs for such edits is in `inferred_types` and
//! `type_declarations`.

use laros_base::ItemKind;
use laros_db::{ItemId, LarosDb, file_items, infer, match_report};
use laros_diagnostics::messages::T025;

use crate::{
    Keys, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const TYPES: &str = "lib/types.lr";
const MATCHES: &str = "lib/matches.lr";
const CALLER: &str = "lib/caller.lr";

const PROJECT: [(&str, &str); 3] = [
    (
        TYPES,
        "record User { string name }
record Admin { string name }
union Account = type User | type Admin
union Plan = Free | Pro
",
    ),
    (
        MATCHES,
        "import { Account, Admin, Plan, User } from \"./types\"
function string label(Account who) {
  return match (who) { User u => u.name; Admin a => \"Admin @{a.name}\" }
}
function string price(Plan plan) {
  return match (plan) { Free => \"0\"; Pro => \"5\" }
}
function Account same(Account who) { return who }
function Plan planOf(string name) { return planOf(name) }
",
    ),
    (
        CALLER,
        "import { Account } from \"./types\"
import { label, planOf } from \"./matches\"
function string line(Account who) {
  return match (planOf(label(who))) { Free => \"free\"; Pro => \"paid\" }
}
",
    ),
];

/// The two queries that check a body.
const CHECKS: [&str; 2] = ["infer", "match_report"];

/// A `match` that has no arm for `cases` after an edit.
struct Missing {
    path: &'static str,
    whole: &'static str,
    cases: &'static str,
    example: &'static str,
}

struct Edit {
    path: &'static str,
    from: &'static str,
    to: &'static str,
    runs: &'static [(&'static str, &'static [&'static str])],
    says: &'static [Missing],
}

/// Every error in the body of a function: what `infer` and `match_report` find.
fn errors(db: &LarosDb) -> Vec<Shown> {
    PROJECT
        .iter()
        .flat_map(|(path, _)| errors_in(db, path))
        .collect()
}

fn errors_in(db: &LarosDb, path: &str) -> Vec<Shown> {
    let mut found = Vec::new();
    let file = db.laros_file(&fp(path)).expect("a Laros file");
    for item in file_items(db, file).all_items() {
        if item.key.kind == ItemKind::Function {
            let id = ItemId::new(db, item.key.clone());
            found.extend(shown(db, &infer(db, id).diagnostics));
            found.extend(shown(db, &match_report(db, id).diagnostics));
        }
    }
    found
}

/// What's different from what `edit` should run and say, on the project as it was.
fn difference(edit: &Edit) -> Option<String> {
    let mut db = LarosDb::with_event_logging();
    for (path, source) in PROJECT {
        db.set_file(fp(path), source);
    }
    assert_eq!(errors(&db), []);
    let keys = PROJECT.iter().fold(
        Keys::files(&db, &[TYPES, MATCHES, CALLER]),
        |keys, (path, _)| keys.items(&db, path),
    );
    forget_executed_queries(&db);

    let (_, before) = PROJECT.iter().find(|(path, _)| *path == edit.path)?;
    assert_eq!(before.matches(edit.from).count(), 1, "`{}`", edit.from);
    db.set_file(fp(edit.path), before.replace(edit.from, edit.to));
    let found = errors(&db);
    let mut ran = executed_queries(&db, &keys);
    ran.retain(|(query, _)| CHECKS.contains(&query.as_str()));

    let says: Vec<Shown> = edit
        .says
        .iter()
        .map(|missing| {
            let file = db.source_file(&fp(missing.path)).expect("a file");
            Shown {
                at: (
                    String::from(missing.path),
                    Some(nth_range(&file.text(&db), missing.whole, 0)),
                ),
                text: Some(String::from(missing.whole)),
                ..Shown::saying(T025::LeftOut {
                    cases: missing.cases,
                    example: missing.example,
                })
            }
        })
        .collect();
    let expected = queries(edit.runs);
    (ran != expected || found != says).then(|| {
        format!(
            "`{}` to `{}`\n  runs {ran:#?}\n  and not {expected:#?}\n  and says {found:#?}\n  and not {says:#?}",
            edit.from, edit.to
        )
    })
}

fn assert_edits(edits: &[Edit]) {
    let wrong: Vec<String> = edits.iter().filter_map(difference).collect();
    assert!(
        wrong.is_empty(),
        "{} of {} edits are wrong:\n\n{}",
        wrong.len(),
        edits.len(),
        wrong.join("\n\n")
    );
}

#[test]
fn an_edit_in_a_body_checks_the_matches_of_that_body_alone() {
    assert_edits(&[
        Edit {
            path: MATCHES,
            from: "\nfunction string label(Account who) {",
            to: "\n\n<!-- The name to show. -->\nfunction string label(Account who) {\n  <!-- by kind -->",
            runs: &[],
            says: &[],
        },
        // `line` calls `label`, and has a `match` of its own.
        Edit {
            path: MATCHES,
            from: "\"Admin @{a.name}\"",
            to: "\"The admin @{a.name}\"",
            runs: &[("label", &["infer", "match_report"])],
            says: &[],
        },
        Edit {
            path: MATCHES,
            from: "; Pro => \"5\"",
            to: "",
            runs: &[("price", &["infer", "match_report"])],
            says: &[Missing {
                path: MATCHES,
                whole: "match (plan) { Free => \"0\" }",
                cases: "`Pro`",
                example: "Pro",
            }],
        },
        Edit {
            path: MATCHES,
            from: "{ return who }",
            to: "{ return same(who) }",
            runs: &[("same", &["infer", "match_report"])],
            says: &[],
        },
    ]);
}

#[test]
fn another_case_checks_each_match_on_its_union_again() {
    assert_edits(&[Edit {
        path: TYPES,
        from: "Free | Pro",
        to: "Free | Pro | Team",
        runs: &[
            ("price", &["infer", "match_report"]),
            ("line", &["infer", "match_report"]),
        ],
        says: &[
            Missing {
                path: MATCHES,
                whole: "match (plan) { Free => \"0\"; Pro => \"5\" }",
                cases: "`Team`",
                example: "Team",
            },
            Missing {
                path: CALLER,
                whole: "match (planOf(label(who))) { Free => \"free\"; Pro => \"paid\" }",
                cases: "`Team`",
                example: "Team",
            },
        ],
    }]);
}

#[test]
fn another_return_type_checks_the_matches_on_its_calls_again() {
    assert_edits(&[Edit {
        path: MATCHES,
        from: "function Plan planOf",
        to: "function Plan? planOf",
        runs: &[
            ("planOf", &["infer", "match_report"]),
            ("line", &["infer", "match_report"]),
        ],
        says: &[Missing {
            path: CALLER,
            whole: "match (planOf(label(who))) { Free => \"free\"; Pro => \"paid\" }",
            cases: "`null`",
            example: "null",
        }],
    }]);
}

/// A field is no case: `label` reads a field of each record, and its arms stay as they are.
#[test]
fn another_field_of_a_record_checks_no_match_on_its_union_again() {
    assert_edits(&[Edit {
        path: TYPES,
        from: "record User { string name }",
        to: "record User { string name; number age }",
        runs: &[("label", &["infer"])],
        says: &[],
    }]);
}

/// "`infer` reads `signature_body` where that has an attribute or a default", and so does `match_report`: `price` has
/// no code in its signature, and `priceOrMore` has a default.
#[test]
fn a_type_written_in_another_way_checks_only_the_matches_beside_a_default_again() {
    let source = "\
union Plan = Free | Pro
function string price(Plan plan, Async<string> note) {
  return match (plan) { Free => \"0\"; Pro => \"5\" }
}
function string priceOrMore(Plan plan, Async<string> note, number more = 1) {
  return match (plan) { Free => \"0\"; Pro => \"@{more}\" }
}
";
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(MATCHES), source);
    assert_eq!(errors_in(&db, MATCHES), []);
    let keys = Keys::files(&db, &[MATCHES]).items(&db, MATCHES);
    forget_executed_queries(&db);

    // The same type: an `Async` that says nothing of its error has none.
    db.set_file(
        fp(MATCHES),
        source.replace("Async<string>", "Async<string, never>"),
    );
    assert_eq!(errors_in(&db, MATCHES), []);
    let mut ran = executed_queries(&db, &keys);
    ran.retain(|(query, _)| {
        [&CHECKS[..], &["signature_body"]]
            .concat()
            .contains(&query.as_str())
    });
    assert_eq!(
        ran,
        queries(&[
            ("price", &["signature_body"]),
            ("priceOrMore", &["infer", "match_report", "signature_body"]),
        ])
    );
}
