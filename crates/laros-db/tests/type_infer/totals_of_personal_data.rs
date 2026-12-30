//! One value made of many labeled ones has their label (Language specification → Types → Labels, rule 1): the text of
//! `users.map((User u) => u.email).join(", ")` is personal data, and so is a total of salaries.

use laros_diagnostics::messages::T010;

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name; Pii<string> email; Pii<number> salary; Pii<Money<Inr>> pay; Pii<Duration> overtime; Pii<List<string>> tags }
function void show(List<User> users, List<Pii<string>> emails, List<Pii<number>> salaries) {
",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn a_text_joined_from_labeled_texts_has_their_label() {
    IN_SHOW.assert_types(&[
        (
            "Pii<string> all = emails.join(\", \")",
            &[
                "emails: List<Pii<string>>",
                "\", \": string",
                "emails.join(\", \"): Pii<string>",
            ],
        ),
        (
            "Pii<string> all = users.map((User u) => u.email).join(\", \")",
            &[
                "users: List<User>",
                "u: User",
                "u.email: Pii<string>",
                "(User u) => u.email: (User) => Pii<string>",
                "users.map((User u) => u.email): List<Pii<string>>",
                "\", \": string",
                "users.map((User u) => u.email).join(\", \"): Pii<string>",
            ],
        ),
    ]);
    IN_SHOW.assert_mistakes(vec![(
        "string all = «users.map((User u) => u.email).join(\", \")»",
        T010::LabelNeedsReveal { inner: "string" }.into(),
        "string all = users.map((User u) => u.name).join(\", \")",
    )]);
}

#[test]
fn a_total_of_labeled_values_has_their_label() {
    IN_SHOW.assert_types(&[
        (
            "Pii<number> all = salaries.sum()",
            &["salaries: List<Pii<number>>", "salaries.sum(): Pii<number>"],
        ),
        (
            "Pii<Money<Inr>> all = users.map((User u) => u.pay).sum()",
            &[
                "users: List<User>",
                "u: User",
                "u.pay: Pii<Money<Inr>>",
                "(User u) => u.pay: (User) => Pii<Money<Inr>>",
                "users.map((User u) => u.pay): List<Pii<Money<Inr>>>",
                "users.map((User u) => u.pay).sum(): Pii<Money<Inr>>",
            ],
        ),
        (
            "Pii<Duration> all = users.map((User u) => u.overtime).sum()",
            &[
                "users: List<User>",
                "u: User",
                "u.overtime: Pii<Duration>",
                "(User u) => u.overtime: (User) => Pii<Duration>",
                "users.map((User u) => u.overtime): List<Pii<Duration>>",
                "users.map((User u) => u.overtime).sum(): Pii<Duration>",
            ],
        ),
    ]);
    IN_SHOW.assert_mistakes(vec![(
        "number all = «salaries.sum()»",
        T010::LabelNeedsReveal { inner: "number" }.into(),
        "number all = users.map((User u) => u.name.length).sum()",
    )]);
}

/// How many items there are is personal too, so the label is on the whole list.
#[test]
fn a_list_made_of_labeled_lists_has_the_label_as_a_whole() {
    IN_SHOW.assert_types(&[(
        "Pii<List<string>> all = users.flatMap((User u) => u.tags)",
        &[
            "users: List<User>",
            "u: User",
            "u.tags: Pii<List<string>>",
            "(User u) => u.tags: (User) => Pii<List<string>>",
            "users.flatMap((User u) => u.tags): Pii<List<string>>",
        ],
    )]);
    IN_SHOW.assert_mistakes(vec![(
        "List<Pii<string>> all = «users.flatMap((User u) => u.tags)»",
        does_not_fit("Pii<List<string>>", "List<Pii<string>>").into(),
        "List<Pii<string>> all = users.map((User u) => u.email)",
    )]);
}
