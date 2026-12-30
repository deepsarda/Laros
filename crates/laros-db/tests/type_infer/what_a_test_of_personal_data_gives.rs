//! A comparison and an `is` on a value with the label `Pii` (Language specification → Types → Labels, rules 6 and 7):
//! "A yes or no that's worked out has no label." What a function answers, and a yes or no that's stored, is in
//! `a_yes_or_no_about_personal_data`.

use laros_diagnostics::messages::T010;

use crate::programs::{Around, Says, assert_rows};
use crate::rows_in_a_project::InProject;

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string id; Pii<string> email }
record Team { string name; List<User> members }
union Shape = Circle(number r) | Dot
record Mail { string address }
record Phone { string digits }
union Contact = type Mail | type Phone
function void show(User me, User you, Team ours, Team theirs, Pii<number> salary, Pii<string>? maybe, Pii<Shape> shape, Pii<Contact> contact, string typed, Pii<boolean> sure, boolean open) {
  ",
    after: "\n}\n",
};

/// A label comes off only with `reveal`.
fn labeled(inner: &str) -> Vec<Says> {
    vec![T010::LabelNeedsReveal { inner }.into()]
}

#[test]
fn a_comparison_of_personal_data_gives_a_plain_yes_or_no() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "boolean same = me.email == you.email",
                &[
                    "me: User",
                    "me.email: Pii<string>",
                    "you: User",
                    "you.email: Pii<string>",
                    "me.email == you.email: boolean",
                ],
            ),
            // On either side.
            (
                "boolean other = typed != me.email",
                &[
                    "typed: string",
                    "me: User",
                    "me.email: Pii<string>",
                    "typed != me.email: boolean",
                ],
            ),
            (
                "boolean low = salary < 3",
                &["salary: Pii<number>", "3: number", "salary < 3: boolean"],
            ),
            // Two records with a labeled field, and two that hold such records.
            (
                "boolean same = me == you",
                &["me: User", "you: User", "me == you: boolean"],
            ),
            (
                "boolean same = ours == theirs",
                &["ours: Team", "theirs: Team", "ours == theirs: boolean"],
            ),
            (
                "boolean all = me.email == typed && !sure || open",
                &[
                    "me: User",
                    "me.email: Pii<string>",
                    "typed: string",
                    "me.email == typed: boolean",
                    "sure: Pii<boolean>",
                    "!sure: boolean",
                    "me.email == typed && !sure: boolean",
                    "open: boolean",
                    "me.email == typed && !sure || open: boolean",
                ],
            ),
            // One that's kept with the label is fine too (rule 3).
            (
                "Pii<boolean> kept = me.email == you.email",
                &[
                    "me: User",
                    "me.email: Pii<string>",
                    "you: User",
                    "you.email: Pii<string>",
                    "me.email == you.email: boolean",
                ],
            ),
            // Nothing personal is compared here.
            (
                "boolean same = me.id == you.id",
                &[
                    "me: User",
                    "me.id: string",
                    "you: User",
                    "you.id: string",
                    "me.id == you.id: boolean",
                ],
            ),
            // "The `null` sits outside the label."
            (
                "boolean there = maybe != null",
                &[
                    "maybe: Pii<string>?",
                    "null: Pii<string>?",
                    "maybe != null: boolean",
                ],
            ),
        ],
        // The value itself keeps its label.
        vec![(
            "string same = if (me.email == you.email) «me.email» else typed",
            labeled("string"),
        )],
    );
}

/// "An `if` may branch on it", and "a name that a test narrows keeps the label."
#[test]
fn a_branch_may_test_personal_data_and_its_names_stay_personal() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "if (me.email == typed) { boolean yes = true }",
                &[
                    "me: User",
                    "me.email: Pii<string>",
                    "typed: string",
                    "me.email == typed: boolean",
                    "true: boolean",
                ],
            ),
            (
                "boolean round = shape is Circle",
                &["shape: Pii<Shape>", "shape is Circle: boolean"],
            ),
            (
                "if (shape is Circle) { Pii<number> r = shape.r }",
                &[
                    "shape: Pii<Shape>",
                    "shape is Circle: boolean",
                    "shape: Pii<Shape>",
                    "shape.r: Pii<number>",
                ],
            ),
            (
                "if (maybe != null) { Pii<string> email = maybe }",
                &[
                    "maybe: Pii<string>?",
                    "null: Pii<string>?",
                    "maybe != null: boolean",
                    "maybe: Pii<string>",
                ],
            ),
            // Where the test is false too.
            (
                "if (contact is Mail) { return }\nPii<string> digits = contact.digits",
                &[
                    "contact: Pii<Contact>",
                    "contact is Mail: boolean",
                    "contact: Pii<Phone>",
                    "contact.digits: Pii<string>",
                ],
            ),
            // "No label follows a branch."
            (
                "string word = if (sure) \"yes\" else \"no\"",
                &[
                    "sure: Pii<boolean>",
                    "\"yes\": string",
                    "\"no\": string",
                    "if (sure) \"yes\" else \"no\": string",
                ],
            ),
        ],
        vec![
            (
                "if (shape is Circle) { number r = «shape.r» }",
                labeled("number"),
            ),
            (
                "if (contact is Mail) { return }\nstring digits = «contact.digits»",
                labeled("string"),
            ),
            (
                "if (maybe != null) { string email = «maybe» }",
                labeled("string"),
            ),
        ],
    );
}

/// "The `?` goes outside the label" (rule 8), and "a name that a test narrows keeps the label" (rule 6).
#[test]
fn personal_data_that_may_be_null_keeps_its_label_after_an_is() {
    const MAYBE: InProject<'static> = InProject {
        path: "lib/a.lr",
        item: "show",
        before: "\
record Staff { string desk }
record Guest { string host }
union Who = type Staff | type Guest
union Shape = Circle(number r) | Dot
function void show(Pii<Who>? who, Pii<Shape>? shape, Pii<string>? mail) {",
        after: "}\n",
        beside: &[],
        without_a_type: &[],
    };
    MAYBE.assert_types(&[
        (
            "if (who is Staff) { Pii<string> desk = who.desk }",
            &[
                "who: Pii<Who>?",
                "who is Staff: boolean",
                "who: Pii<Staff>",
                "who.desk: Pii<string>",
            ],
        ),
        (
            "if (shape is Circle) { Pii<number> r = shape.r }",
            &[
                "shape: Pii<Shape>?",
                "shape is Circle: boolean",
                "shape: Pii<Shape>",
                "shape.r: Pii<number>",
            ],
        ),
        // "For a `Pii<string>?` it's `string` or `Pii<string>`, and the value keeps its label after either."
        (
            "if (mail is string) { Pii<string> to = mail }",
            &[
                "mail: Pii<string>?",
                "mail is string: boolean",
                "mail: Pii<string>",
            ],
        ),
        (
            "if (mail is Pii<string>) { Pii<string> to = mail }",
            &[
                "mail: Pii<string>?",
                "mail is Pii<string>: boolean",
                "mail: Pii<string>",
            ],
        ),
    ]);
    let labeled = |inner| T010::LabelNeedsReveal { inner }.into();
    MAYBE.assert_mistakes(vec![
        (
            "if (who is Staff) { string desk = «who.desk» }",
            labeled("string"),
            "if (who is Staff) { Pii<string> desk = who.desk }",
        ),
        (
            "if (mail is string) { string to = «mail» }",
            labeled("string"),
            "if (mail is string) { Pii<string> to = mail }",
        ),
        (
            "if (mail is Pii<string>) { string to = «mail» }",
            labeled("string"),
            "if (mail is Pii<string>) { Pii<string> to = mail }",
        ),
    ]);
}
