//! Which edits ask again what the project's providers give, and what each type gets then: `provided(type)` reads the
//! signatures of the providers, and nothing else of them (Language specification → Effects and contexts → Provided
//! values).
//!
//! The rows list `once_per_app` and `provided` alone. When a `signature` is worked out again is in `type_declarations`.

use laros_db::{LarosDb, TypeDefKeyId, file_items, provided};
use laros_types::{Provided, TypeDefId};

use Provided::{Always, OrNone, OrRefusal};

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries};

const SHOP: &str = "shop.server.lr";
const LIBRARY: &str = "lib/a.lr";

const PROJECT: [(&str, &str); 2] = [
    (
        SHOP,
        "\
record Cart { number count }
record Rollout { boolean newCheckout }
record Stock { number left }

@provides
function Cart? cart() { return null }

@provides
function Rollout rollout() { return Rollout { newCheckout: true } }

function Stock stock(number most) { return Stock { left: most } }
",
    ),
    (
        LIBRARY,
        "function number twice(number n) { return n * 2 }\n",
    ),
];

/// What a `Cart`, a `Rollout` and a `Stock` get, in this order.
type Gives = [Option<Provided>; 3];

/// The names of queries, each beside what they run for.
type Runs = Vec<(&'static str, &'static [&'static str])>;

struct Edit {
    path: &'static str,
    from: &'static str,
    to: &'static str,
    /// What runs of `once_per_app`, which reads all of them, and of `provided`.
    runs: Runs,
    gives: Gives,
}

/// Each type is asked about again, since one of the providers changed.
fn each_type() -> Runs {
    vec![
        ("", &["once_per_app"]),
        ("type:Cart", &["provided"]),
        ("type:Rollout", &["provided"]),
        ("type:Stock", &["provided"]),
    ]
}

fn given(db: &LarosDb) -> Gives {
    let shop = db.laros_file(&fp(SHOP)).expect("a Laros file");
    let items = file_items(db, shop);
    let types = items.all_items().filter(|item| item.key.kind.is_type());
    let given: Vec<_> = types
        .map(|ty| provided(db, TypeDefKeyId::new(db, TypeDefId::Item(ty.key.clone()))))
        .collect();
    given.try_into().expect("three types")
}

/// What's different from what `edit` should run and give, on the project as it was.
fn difference(edit: &Edit) -> Option<String> {
    let mut db = LarosDb::with_event_logging();
    for (path, source) in PROJECT {
        db.set_file(fp(path), source);
    }
    assert_eq!(given(&db), [Some(OrNone), Some(Always), None]);
    let keys = Keys::files(&db, &[SHOP, LIBRARY])
        .items(&db, SHOP)
        .items(&db, LIBRARY);
    forget_executed_queries(&db);

    let (_, before) = PROJECT.iter().find(|(path, _)| *path == edit.path)?;
    assert_eq!(before.matches(edit.from).count(), 1, "`{}`", edit.from);
    db.set_file(fp(edit.path), before.replace(edit.from, edit.to));
    let gives = given(&db);
    let mut ran = executed_queries(&db, &keys);
    ran.retain(|(query, _)| ["once_per_app", "provided"].contains(&query.as_str()));
    let expected = queries(&edit.runs);
    (ran != expected || gives != edit.gives).then(|| {
        format!(
            "`{}` to `{}`\n  runs {ran:#?}\n  and not {expected:#?}\n  and gives {gives:?}, not {:?}",
            edit.from, edit.to, edit.gives
        )
    })
}

fn assert_edits(edits: &[Edit]) {
    let wrong: Vec<String> = edits.iter().filter_map(difference).collect();
    let (count, wrong_ones) = (edits.len(), wrong.len());
    assert!(
        wrong.is_empty(),
        "{wrong_ones} of {count} edits are wrong:\n\n{}",
        wrong.join("\n\n")
    );
}

#[test]
fn an_edit_beside_the_signatures_of_the_providers_asks_nothing_again() {
    let edit = |path, from, to| Edit {
        path,
        from,
        to,
        runs: vec![],
        gives: [Some(OrNone), Some(Always), None],
    };
    assert_edits(&[
        edit(
            SHOP,
            "@provides\nfunction Cart? cart()",
            "<!-- The cart. -->\n@provides\n\nfunction Cart? cart()",
        ),
        // The body of a provider.
        edit(SHOP, "newCheckout: true", "newCheckout: false"),
        edit(SHOP, "{ return null }", "{ return Cart { count: 1 } }"),
        // A function that provides nothing, in the same file and in an ordinary one.
        edit(
            SHOP,
            "Stock stock(number most)",
            "Stock? stock(number? most)",
        ),
        edit(
            LIBRARY,
            "number twice(number n)",
            "number? twice(number? n)",
        ),
    ]);
}

/// The fields of a record are declared in the file that has the providers, so they're read again, and give the same.
#[test]
fn another_field_of_a_provided_type_asks_about_no_type_again() {
    assert_edits(&[Edit {
        path: SHOP,
        from: "number count }",
        to: "number count; string? note }",
        runs: vec![("", &["once_per_app"])],
        gives: [Some(OrNone), Some(Always), None],
    }]);
}

/// The other types get what they had, so nobody who reads one of them is checked again.
#[test]
fn another_answer_of_a_provider_changes_what_its_own_type_gets() {
    assert_edits(&[
        Edit {
            path: SHOP,
            from: "function Cart? cart() { return null }",
            to: "function Cart cart() { return Cart { count: 1 } }",
            runs: each_type(),
            gives: [Some(Always), Some(Always), None],
        },
        Edit {
            path: SHOP,
            from: "function Rollout rollout() { return Rollout { newCheckout: true } }",
            to: "function Result<Rollout, Denial> rollout() { return Err(Forbidden) }",
            runs: each_type(),
            gives: [Some(OrNone), Some(OrRefusal), None],
        },
        // Another provider.
        Edit {
            path: SHOP,
            from: "function Stock stock(number most) { return Stock { left: most } }",
            to: "@provides\nfunction Stock stock() { return Stock { left: 3 } }",
            runs: each_type(),
            gives: [Some(OrNone), Some(Always), Some(Always)],
        },
        // A second one for a type, which is an error. Where the two differ, neither counts.
        Edit {
            path: SHOP,
            from: "function Stock stock(number most) { return Stock { left: most } }",
            to: "@provides\nfunction Cart? savedCart() { return null }",
            runs: each_type(),
            gives: [Some(OrNone), Some(Always), None],
        },
        Edit {
            path: SHOP,
            from: "function Stock stock(number most) { return Stock { left: most } }",
            to: "@provides\nfunction Cart savedCart() { return Cart { count: 1 } }",
            runs: each_type(),
            gives: [Some(Provided::Unknown), Some(Always), None],
        },
        // One that's gone.
        Edit {
            path: SHOP,
            from: "@provides\nfunction Rollout rollout()",
            to: "function Rollout rollout()",
            runs: each_type(),
            gives: [Some(OrNone), None, None],
        },
    ]);
}
