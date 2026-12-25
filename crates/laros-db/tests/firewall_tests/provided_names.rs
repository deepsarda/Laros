//! What a clause gives a body, like the `Viewer` of `requires Viewer`, stands in the signature
//! body. A block asks for it only at a name that would be an error without it: a clause
//! whose type is found nowhere "has the error, and each use of that name in the code the clause is
//! for, like `Viewer.userId`, is `Unknown` with none of its own" (Compiler → 10. The front end →
//! Name resolution → Scopes inside a body, rule 4). So an edit of a clause resolves only the blocks
//! with such a name again, and an edit of anything else in the signature resolves none.

use laros_db::{LarosDb, SourceFile, front_end_diagnostics};
use laros_diagnostics::Code;

use crate::{
    Keys, REPARSE, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const PATH: &str = "lib/bills.lr";

/// Three functions with the same clause: one uses its value, one uses no name, and one has a
/// capitalized name that may be a case.
const SRC: &str = concat!(
    "record Bill { number total }\n",
    "function string named() requires Viewer { return Viewer.name }\n",
    "function string quiet() requires Viewer { return \"b\" }\n",
    "function List<Bill> waits() requires Viewer { return [Large] }\n",
);

/// The error of a clause of `src` with the type `name`, at the `nth` `name` there.
fn no_type(src: &str, name: &str, nth: usize) -> Shown {
    Shown {
        code: Code::F034,
        at: (String::from(PATH), Some(nth_range(src, name, nth))),
        text: Some(String::from(name)),
        message: format!("no type named {name} is declared or imported"),
        fix: format!("Check the spelling, or import it: import {{ {name} }} from \"…\"."),
        edit: None,
    }
}

fn errors(db: &LarosDb, file: SourceFile) -> Vec<Shown> {
    shown(
        db,
        &front_end_diagnostics(db, file.laros(db).expect("a Laros file")),
    )
}

#[test]
fn an_edit_of_a_clause_resolves_only_the_block_that_uses_its_value_again() {
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), SRC);
    let before = [
        no_type(SRC, "Viewer", 0),
        no_type(SRC, "Viewer", 2),
        no_type(SRC, "Viewer", 3),
    ];
    assert_eq!(errors(&db, file), before);
    let keys = Keys::files(&db, &[PATH]).items(&db, PATH);
    forget_executed_queries(&db);

    // `Viewer` and `Seller` are as long as each other, so no place moves.
    let edited = SRC.replace("requires Viewer", "requires Seller");
    db.set_file(fp(PATH), edited.as_str());
    let found = front_end_diagnostics(&db, file.laros(&db).expect("a Laros file"));
    let signature_only = &[
        "lowered_body_pair",
        "lowered_signature_body_pair",
        "signature_body",
        "signature_resolution",
    ];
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
            ("named", signature_only),
            ("named", &["provided_names", "body_resolution"]),
            ("quiet", signature_only),
            ("waits", signature_only),
        ])
    );
    let not_declared = Shown {
        code: Code::F007,
        at: (String::from(PATH), Some(nth_range(&edited, "Viewer", 0))),
        text: Some(String::from("Viewer")),
        message: String::from("`Viewer` isn't declared"),
        fix: String::from("Check the spelling, or declare or import it."),
        edit: None,
    };
    // A declaration's block is reported before its signature.
    assert_eq!(
        shown(&db, &found),
        [
            not_declared,
            no_type(&edited, "Seller", 0),
            no_type(&edited, "Seller", 1),
            no_type(&edited, "Seller", 2),
        ]
    );

    db.set_file(fp(PATH), SRC);
    assert_eq!(errors(&db, file), before, "the edit undone");
}

/// `Bill` and `Sale` are as long as each other, so no place moves. The clauses give the block the same
/// names as before, which is all it asked of the signature.
#[test]
fn an_edit_of_a_parameters_type_resolves_no_block_again_that_uses_a_clauses_value() {
    let src = concat!(
        "record Bill { number total }\n",
        "record Sale { number total }\n",
        "function string named(Bill bill) requires Viewer { return Viewer.name }\n",
    );
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), src);
    assert_eq!(errors(&db, file), [no_type(src, "Viewer", 0)]);
    let keys = Keys::files(&db, &[PATH]).items(&db, PATH);
    forget_executed_queries(&db);

    let edited = src.replace("Bill bill", "Sale bill");
    db.set_file(fp(PATH), edited.as_str());
    let found = front_end_diagnostics(&db, file.laros(&db).expect("a Laros file"));
    let lowered = &["lowered_body_pair", "lowered_signature_body_pair"];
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
            ("Bill", lowered),
            ("Sale", lowered),
            ("named", lowered),
            (
                "named",
                &["signature_body", "signature_resolution", "provided_names"],
            ),
        ])
    );
    assert_eq!(shown(&db, &found), [no_type(&edited, "Viewer", 0)]);
}
