//! The design's `accounts.lr`, with the edits of its table (Compiler → 11. Type checking → Queries, and what an edit
//! rebuilds). `people.lr` uses it from outside, and each of its functions reads another part.

use laros_diagnostics::messages::T010;

use crate::after_an_edit::{CHECKED, Edit, Files, MEMBERS, assert_edits};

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
