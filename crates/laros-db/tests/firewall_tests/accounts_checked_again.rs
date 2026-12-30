//! The design's `accounts.lr`, with the edits of its table (Compiler → 11. Type checking → Queries, and what an edit
//! rebuilds). `people.lr` uses it from outside, and each of its functions reads another part.

use laros_diagnostics::messages::{T010, T014, T025, T034};

use crate::after_an_edit::{CHECKED, Edit, Files, MEMBERS, NEW, assert_edits, looked_up_again};

const ACCOUNTS: &str = "lib/accounts.lr";
const PEOPLE: &str = "lib/people.lr";

const PROJECT: &Files = &[
    (
        ACCOUNTS,
        "\
record User { string name }
record Admin { string name; List<string> permissions }

union Account = type User | type Admin

function string label(Account who) {
  if (who is Admin) {
    return \"Admin @{who.name}\"
  }
  return who.name
}

function List<string> labels(User asha, Admin root) {
  List<Account> all = [asha, root]
  return all.map((Account a) => label(a))
}
",
    ),
    (
        PEOPLE,
        "\
import { Account, Admin, User, label, labels } from \"./accounts\"

function number howMany(User asha, Admin root) { return labels(asha, root).length }
function boolean isRoot(Account who) { return label(who) == \"Admin root\" }
function string kind(Account who) { return match (who) { User(_) => \"user\"; Admin(_) => \"admin\" } }
function Account same(Account who) { return who }
",
    ),
];

#[test]
fn a_comment_or_an_empty_line_checks_nothing_again() {
    let comment = |path, from, to| Edit {
        path,
        from,
        to,
        runs: vec![],
        equal: &[],
        says: vec![],
    };
    assert_edits(
        PROJECT,
        &[
            comment(
                ACCOUNTS,
                "record User",
                "<!-- Who signs in. -->\n\nrecord User",
            ),
            comment(
                ACCOUNTS,
                "string name; List",
                "string name <!-- in full -->\n  List",
            ),
            comment(
                ACCOUNTS,
                "= type User |",
                "=\n  <!-- most of them -->\n  type User |",
            ),
            comment(
                ACCOUNTS,
                "label(Account who) {",
                "label(<!-- anyone --> Account who) {\n\n",
            ),
            comment(ACCOUNTS, "=> label(a)", "=> <!-- by kind --> label(a)"),
            comment(
                PEOPLE,
                "function Account same",
                "\n<!-- For later. -->\nfunction Account same",
            ),
        ],
    );
}

#[test]
fn an_edit_in_a_body_checks_that_body_alone() {
    let in_a_body = |path, from, to, body, equal| Edit {
        path,
        from,
        to,
        runs: vec![(body, CHECKED)],
        equal,
        says: vec![],
    };
    assert_edits(
        PROJECT,
        &[
            // The text isn't in what `infer` gives.
            in_a_body(
                ACCOUNTS,
                "\"Admin @{",
                "\"The admin @{",
                "label",
                &["label"],
            ),
            // A local is held by its number.
            in_a_body(
                ACCOUNTS,
                "(Account a) => label(a)",
                "(Account each) => label(each)",
                "labels",
                &["labels"],
            ),
            in_a_body(
                ACCOUNTS,
                "=> label(a)",
                "=> \"@{label(a)}!\"",
                "labels",
                &[],
            ),
            in_a_body(
                PEOPLE,
                "{ return who }",
                "{ return same(who) }",
                "same",
                &[],
            ),
        ],
    );
}

#[test]
fn another_signature_checks_what_calls_it_again() {
    let found = "string?";
    assert_edits(
        PROJECT,
        &[Edit {
            path: ACCOUNTS,
            from: "function string label",
            to: "function string? label",
            runs: vec![
                ("label", &["signature", "decl_checks", "infer"]),
                ("labels", CHECKED),
                ("isRoot", CHECKED),
            ],
            equal: &["label"],
            // `isRoot` compares it, so it still fits there.
            says: vec![(ACCOUNTS, "=> «label(a)»", T010::MaybeNull { found }.into())],
        }],
    );
}

#[test]
fn a_caller_that_still_fits_another_signature_comes_out_equal() {
    assert_edits(
        PROJECT,
        &[Edit {
            path: ACCOUNTS,
            from: "label(Account who)",
            to: "label(Account who, boolean isLoud = false)",
            runs: vec![
                ("label", &["signature", "decl_checks"]),
                ("label", CHECKED),
                ("labels", &["infer"]),
                ("isRoot", &["infer"]),
                ("type:Account", &["impls_of"]),
                ("type:Admin", &["impls_of"]),
                ("type:User", &["impls_of"]),
            ],
            equal: &["isRoot", "labels"],
            says: vec![],
        }],
    );
}

#[test]
fn another_member_of_a_union_checks_what_puts_a_value_in_it_tests_or_matches_one_again() {
    let not_in_guest = T014::FieldNotInEachCase {
        r#type: "Account",
        name: "name",
        none: "Guest",
        value: "who",
        case: "User",
    };
    assert_edits(
        PROJECT,
        &[Edit {
            path: ACCOUNTS,
            from: "\n\nunion Account = type User | type Admin",
            to: "\nrecord Guest { string nickname }\n\nunion Account = type User | type Admin | type Guest",
            runs: vec![
                ("Guest", NEW),
                ("type:Guest", &["impls_of", "inhabited"]),
                ("Account", MEMBERS),
                ("type:Account", &["impls_of", "inhabited"]),
                ("type:Admin", &["impls_of"]),
                ("type:User", &["impls_of"]),
                ("label", CHECKED),
                ("labels", &["infer"]),
                ("kind", CHECKED),
            ],
            // `labels` never relied on two members, and what `kind` leaves out is said by its `match_report`.
            equal: &["kind", "labels"],
            says: vec![
                (ACCOUNTS, "return «who.name»", not_in_guest.into()),
                (
                    PEOPLE,
                    "«match (who) { User(_) => \"user\"; Admin(_) => \"admin\" }»",
                    T025::LeftOut {
                        cases: "`Guest`",
                        example: "Guest(value)",
                    }
                    .into(),
                ),
            ],
        }],
    );
}

/// `Person` is checked against what its members hold, and `Visitor` is a member from another file.
#[test]
fn another_member_of_a_union_checks_the_unions_that_have_that_one_again() {
    const VISITORS: &str = "lib/visitors.lr";
    const PERSONS: &str = "lib/persons.lr";
    let files: &Files = &[
        (
            VISITORS,
            "\
record User { string name }
record Guest { string name }
union Visitor = type Guest | Nobody
",
        ),
        (
            PERSONS,
            "\
import { User, Visitor } from \"./visitors\"

union Staff = type User | Bot
union Person = type Staff | type Visitor
",
        ),
    ];
    let edit = |to| Edit {
        path: VISITORS,
        from: "union Visitor = type Guest | Nobody",
        to,
        runs: vec![],
        equal: &[],
        says: vec![],
    };
    let (ty, union) = ("User", "Person");
    let [first, second] = ["Staff", "Visitor"];
    let fits_both = T034::FitsBoth {
        ty,
        union,
        first,
        second,
    };
    assert_edits(
        files,
        &[
            edit("<!-- who comes by -->\nunion Visitor =\n  type Guest | Nobody"),
            Edit {
                runs: vec![
                    ("Visitor", MEMBERS),
                    ("type:Visitor", &["impls_of", "inhabited"]),
                    // They read which `impl`s are in their file.
                    ("type:Guest", &["impls_of"]),
                    ("type:User", &["impls_of"]),
                    ("Person", &["decl_checks"]),
                ],
                says: vec![(PERSONS, "type Staff | type «Visitor»", fits_both.into())],
                ..edit("union Visitor = type Guest | type User | Nobody")
            },
        ],
    );
}

/// `label` reads what an `Admin` holds, and no other body does.
fn of_admin(to: &'static str) -> Edit {
    Edit {
        path: ACCOUNTS,
        from: "List<string> permissions",
        to,
        runs: vec![
            ("Admin", MEMBERS),
            ("type:Admin", &["inhabited"]),
            ("label", &["infer"]),
        ],
        equal: &["label"],
        says: vec![],
    }
}

#[test]
fn another_type_of_a_field_checks_what_reads_the_records_fields_again() {
    assert_edits(PROJECT, &[of_admin("List<number> permissions")]);
}

#[test]
fn another_field_of_a_record_checks_what_reads_its_fields_again() {
    let mut edit = of_admin("List<string> permissions; number level");
    edit.runs.extend([
        ("type:Account", ["impls_of"].as_slice()),
        ("type:Admin", &["impls_of"]),
        ("type:User", &["impls_of"]),
    ]);
    assert_edits(PROJECT, &[edit]);
}

/// Its name is new in the file, and nothing else there says it.
#[test]
fn another_declaration_checks_nothing_but_itself() {
    let two = |path, from, to, types: &[&'static str]| {
        let mut runs = vec![("two", NEW)];
        runs.extend(types.iter().map(|ty| (*ty, ["impls_of"].as_slice())));
        Edit {
            path,
            from,
            to,
            runs,
            equal: &[],
            says: vec![],
        }
    };
    assert_edits(
        PROJECT,
        &[
            two(
                ACCOUNTS,
                "\n\nfunction List<string> labels",
                "\n\nfunction number two() { return 2 }\n\nfunction List<string> labels",
                &["type:Account", "type:Admin", "type:User"],
            ),
            two(
                PEOPLE,
                "\nfunction Account same",
                "\nfunction number two() { return 2 }\nfunction Account same",
                &[],
            ),
        ],
    );
}

/// What's about one declaration reads that one, which comes out equal when only others of its file change. That's what
/// keeps the edits above from checking all of the file again.
#[test]
fn another_declaration_looks_up_each_of_its_file_and_no_other() {
    for (path, from, to, looked_up) in [
        (
            ACCOUNTS,
            "\n\nunion Account",
            "\n\nfunction number two() { return 2 }\n\nunion Account",
            vec!["Account", "Admin", "User", "label", "labels", "two"],
        ),
        (
            PEOPLE,
            "\nfunction Account same",
            "\nfunction number two() { return 2 }\nfunction Account same",
            vec!["howMany", "isRoot", "kind", "same", "two"],
        ),
        // The list itself comes out equal.
        (ACCOUNTS, "\"Admin @{", "\"The admin @{", vec![]),
    ] {
        assert_eq!(
            looked_up_again(PROJECT, path, from, to),
            looked_up,
            "`{to}`"
        );
    }
}
