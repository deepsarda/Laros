//! A `match` on personal data. A pattern may name the type with its label or without it, as `is` may: "For a
//! `Pii<string>?` it's `string` or `Pii<string>`, and the value keeps its label after either" (Language specification →
//! Expressions → is, and Patterns, rule 7).

use laros_diagnostics::messages::{T010, T012};

use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { Pii<string> email; Pii<string>? phone }
record Staff { string name }
record Guest { string nickname }
union Visitor = type Staff | type Guest
function void show(User who, Pii<Visitor> visitor, string? note) {
",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn a_name_in_a_pattern_has_the_label_of_the_value() {
    IN_SHOW.assert_types(&[
        (
            "Pii<string> x = match (who.phone) { null => \"none\"; Pii<string> p => p }",
            &[
                "who: User",
                "who.phone: Pii<string>?",
                "\"none\": string",
                "p: Pii<string>",
                "match (who.phone) { null => \"none\"; Pii<string> p => p }: Pii<string>",
            ],
        ),
        (
            "Pii<string> x = match (who.phone) { null => \"none\"; string p => p }",
            &[
                "who: User",
                "who.phone: Pii<string>?",
                "\"none\": string",
                "p: Pii<string>",
                "match (who.phone) { null => \"none\"; string p => p }: Pii<string>",
            ],
        ),
        // A bare name.
        (
            "Pii<string> x = match (who.phone) { null => \"none\"; p => p }",
            &[
                "who: User",
                "who.phone: Pii<string>?",
                "\"none\": string",
                "p: Pii<string>",
                "match (who.phone) { null => \"none\"; p => p }: Pii<string>",
            ],
        ),
    ]);
}

#[test]
fn a_member_of_a_labeled_union_has_the_label_too() {
    IN_SHOW.assert_types(&[(
        "Pii<string> x = match (visitor) { Staff s => s.name; Pii<Guest> g => g.nickname }",
        &[
            "visitor: Pii<Visitor>",
            "s: Pii<Staff>",
            "s.name: Pii<string>",
            "g: Pii<Guest>",
            "g.nickname: Pii<string>",
            "match (visitor) { Staff s => s.name; Pii<Guest> g => g.nickname }: Pii<string>",
        ],
    )]);
}

/// `Staff(s)` takes the value out of the case, as `Staff s` does.
#[test]
fn a_member_taken_out_of_its_case_has_the_label_too() {
    IN_SHOW.assert_types(&[(
        "Pii<string> x = match (visitor) { Staff(s) => s.name; Guest(g) => g.nickname }",
        &[
            "visitor: Pii<Visitor>",
            "s: Pii<Staff>",
            "s.name: Pii<string>",
            "g: Pii<Guest>",
            "g.nickname: Pii<string>",
            "match (visitor) { Staff(s) => s.name; Guest(g) => g.nickname }: Pii<string>",
        ],
    )]);
    IN_SHOW.assert_mistakes(vec![(
        "string x = match (visitor) { Staff(s) => «s.name»; Guest(_) => \"a guest\" }",
        T010::LabelNeedsReveal { inner: "string" }.into(),
        "string x = match (visitor) { Staff(_) => \"staff\"; Guest(_) => \"a guest\" }",
    )]);
}

#[test]
fn a_plain_value_has_no_label_in_a_pattern() {
    IN_SHOW.assert_mistakes(vec![(
        "string x = match (note) { null => \"\"; «Pii<string> n» => \"\" }",
        T012::NotMember {
            target: "Pii<string>",
            found: "string",
        }
        .into(),
        "string x = match (note) { null => \"\"; string n => n }",
    )]);
}

#[test]
fn a_named_value_of_a_labeled_one_is_no_plain_value() {
    IN_SHOW.assert_mistakes(vec![(
        "string x = match (who.phone) { null => \"none\"; string p => «p» }",
        T010::LabelNeedsReveal { inner: "string" }.into(),
        "string x = match (who.phone) { null => \"none\"; string p => p.reveal(\"shown to its owner\") }",
    )]);
}
