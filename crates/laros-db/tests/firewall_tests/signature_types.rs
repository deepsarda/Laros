//! The types a signature writes are lowered once, into the signature body, and resolved there
//! (Compiler → 10. The front end → Bodies, What becomes a body: "each is lowered once, into the
//! signature body … and name resolution resolves it there, through `file_scope`: an unknown type
//! is reported once, at the type … so an edit inside a block never changes it"). So an edit
//! inside a block resolves none of them again, and an edit of a type resolves no block again.

use laros_db::{ItemId, LarosDb, SourceFile, file_items, front_end_diagnostics};
use laros_diagnostics::Code;

use crate::{
    Keys, REPARSE, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const PATH: &str = "lib/bills.lr";

/// A signature with a type in every place a function writes one, one of them naming nothing,
/// above a block, and a second function below it.
const SRC: &str = concat!(
    "record Bill { number total }\n",
    "function Bill? largest(List<Bill> bills, Ordr skip = bills.first()) {\n",
    "  Bill? out = null\n",
    "  return out\n",
    "}\n",
    "function number count(List<Bill> bills) { return bills.length }\n",
);

/// "no type named Ordr is declared or imported", at the `nth` `Ordr` of `src`.
fn no_type_ordr(src: &str, nth: usize) -> Shown {
    Shown {
        code: Code::F034,
        at: (String::from(PATH), Some(nth_range(src, "Ordr", nth))),
        text: Some(String::from("Ordr")),
        message: String::from("no type named Ordr is declared or imported"),
        fix: String::from("Check the spelling, or import it: import { Ordr } from \"…\"."),
        edit: None,
    }
}

fn errors(db: &LarosDb, file: SourceFile) -> Vec<Shown> {
    shown(
        db,
        &front_end_diagnostics(db, file.laros(db).expect("a Laros file")),
    )
}

/// An edit inside `largest`'s block, below its signature: the signature's lowered pair comes out
/// equal, so nothing made from it runs, and its one error stands. Below the edit `count` only
/// moved, so its two bodies run and come out equal, and none of its names is resolved again.
#[test]
fn an_edit_inside_a_block_resolves_no_signature_type_again() {
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), SRC);
    assert_eq!(errors(&db, file), [no_type_ordr(SRC, 0)]);
    let keys = Keys::files(&db, &[PATH]).items(&db, PATH);
    forget_executed_queries(&db);

    let edited = SRC.replace("Bill? out = null", "Bill? out = bills.first()");
    db.set_file(fp(PATH), edited.as_str());
    let found = front_end_diagnostics(&db, file.laros(&db).expect("a Laros file"));
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (PATH, REPARSE),
            (
                PATH,
                &["validate", "file_item_source_map", "front_end_diagnostics"],
            ),
            (
                "Bill",
                &["lowered_body_pair", "lowered_signature_body_pair"]
            ),
            (
                "largest",
                &[
                    "lowered_body_pair",
                    "body",
                    "body_resolution",
                    "lowered_signature_body_pair",
                ],
            ),
            (
                "count",
                &[
                    "lowered_body_pair",
                    "body",
                    "lowered_signature_body_pair",
                    "signature_body",
                ],
            ),
        ])
    );
    assert_eq!(shown(&db, &found), [no_type_ordr(&edited, 0)]);
}

/// A type the block writes itself is the block's: naming nothing there, it's the block's error,
/// and the signature's types aren't resolved again. The block asks what its clauses give it, since
/// it had no name found nowhere before.
#[test]
fn a_type_a_block_writes_is_resolved_with_the_block_alone() {
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), SRC);
    assert_eq!(errors(&db, file), [no_type_ordr(SRC, 0)]);
    let keys = Keys::files(&db, &[PATH]).items(&db, PATH);
    forget_executed_queries(&db);

    // `Bill` and `Ordr` are as long as each other, so nothing below moves.
    let edited = SRC.replace("  Bill? out", "  Ordr? out");
    db.set_file(fp(PATH), edited.as_str());
    let found = front_end_diagnostics(&db, file.laros(&db).expect("a Laros file"));
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (PATH, &["parse", "validate", "file_items_with_map"]),
            (PATH, &["front_end_diagnostics"]),
            (
                "Bill",
                &["lowered_body_pair", "lowered_signature_body_pair"]
            ),
            (
                "largest",
                &[
                    "lowered_body_pair",
                    "body",
                    "body_resolution",
                    "provided_names",
                    "lowered_signature_body_pair",
                ],
            ),
            (
                "count",
                &["lowered_body_pair", "lowered_signature_body_pair"],
            ),
        ])
    );
    // A declaration's block is reported before its signature.
    assert_eq!(
        shown(&db, &found),
        [no_type_ordr(&edited, 1), no_type_ordr(&edited, 0)]
    );
}

/// An `impl`'s own two bodies hold its head's types alone, and each function in it is an item of
/// its own: an edit inside one resolves the head no more than another declaration's would.
#[test]
fn an_edit_inside_an_impls_function_resolves_no_type_of_the_impls_head_again() {
    let src = concat!(
        "record Bill { number total }\n",
        "impl Comparable for Ordr {\n",
        "  function number compare(Bill other) { return 1 }\n",
        "}\n",
    );
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), src);
    assert_eq!(errors(&db, file), [no_type_ordr(src, 0)]);
    let items = file_items(&db, file.laros(&db).expect("a Laros file"));
    let [bill, head] = &items.items[..] else {
        panic!("a record and an impl: {:?}", items.items);
    };
    let [compare] = &head.inner[..] else {
        panic!("one function: {:?}", head.inner);
    };
    let keys = Keys::files(&db, &[PATH])
        .item(ItemId::new(&db, bill.key.clone()), "Bill")
        .item(ItemId::new(&db, head.key.clone()), "the impl")
        .item(ItemId::new(&db, compare.key.clone()), "compare");
    forget_executed_queries(&db);

    db.set_file(fp(PATH), src.replace("return 1", "return other.total"));
    let found = front_end_diagnostics(&db, file.laros(&db).expect("a Laros file"));
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (PATH, REPARSE),
            (
                PATH,
                &["validate", "file_item_source_map", "front_end_diagnostics"],
            ),
            (
                "Bill",
                &["lowered_body_pair", "lowered_signature_body_pair"]
            ),
            (
                "the impl",
                &["lowered_body_pair", "lowered_signature_body_pair"]
            ),
            (
                "compare",
                &[
                    "lowered_body_pair",
                    "body",
                    "body_resolution",
                    "lowered_signature_body_pair",
                ],
            ),
        ])
    );
    assert_eq!(shown(&db, &found), [no_type_ordr(src, 0)]);
}

/// The other way: a parameter's type named right resolves the signature again, and its error is
/// gone; the block, which refers to the type and doesn't hold it, isn't resolved again.
#[test]
fn an_edit_of_a_parameters_type_resolves_the_signature_and_not_the_block() {
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), SRC);
    assert_eq!(errors(&db, file), [no_type_ordr(SRC, 0)]);
    let largest = file_items(&db, file.laros(&db).expect("a Laros file")).items[1]
        .key
        .clone();
    let block = laros_db::body(&db, ItemId::new(&db, largest.clone()));
    let keys = Keys::files(&db, &[PATH]).items(&db, PATH);
    forget_executed_queries(&db);

    db.set_file(fp(PATH), SRC.replace("Ordr", "Bill"));
    assert_eq!(errors(&db, file), []);
    // `Ordr` and `Bill` are as long as each other, so no place moves. The item tree holds each
    // signature as written, so it changes and the file's scope is read again, and comes out
    // equal: `count`'s and `Bill`'s signatures aren't resolved again.
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (PATH, REPARSE),
            (
                PATH,
                &[
                    "validate",
                    "file_item_source_map",
                    "file_scope_with_errors",
                    "front_end_diagnostics",
                ],
            ),
            (
                "Bill",
                &["lowered_body_pair", "lowered_signature_body_pair"]
            ),
            (
                "largest",
                &[
                    "lowered_body_pair",
                    "lowered_signature_body_pair",
                    "signature_body",
                    "signature_resolution",
                ],
            ),
            (
                "count",
                &["lowered_body_pair", "lowered_signature_body_pair"],
            ),
        ])
    );
    assert_eq!(laros_db::body(&db, ItemId::new(&db, largest)), block);
}
