//! What a test narrows keeps its label (Language specification → Types → Labels, rule 6). That's the label of what was
//! tested, and what's in front of the `?.` has none.

use laros_diagnostics::messages::T010;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const FILE: InProject<'static> = InProject {
    path: "lib/users.lr",
    item: "show",
    before: "\
record Staff { string desk }
record Guest { string host }
union Who = type Staff | type Guest
record User { string name; Pii<string>? mail; Pii<Who> who }
function string greet(string name) { return name }
function string show(User? user) {",
    after: "  return \"\"\n}\n",
    beside: &[],
    without_a_type: &[],
};

/// A label comes off only with `reveal`.
fn labeled(inner: &'static str) -> Says {
    T010::LabelNeedsReveal { inner }.into()
}

#[test]
fn a_test_of_a_labeled_field_gives_no_label_to_what_holds_it() {
    FILE.assert_right(&[
        "if (user?.who is Staff) { string a = greet(user.name) }",
        "if (user?.mail != null) {\n  Pii<string> a = user.mail\n  string b = greet(user.name)\n}",
        "if (user?.mail is Pii<string>) {\n  Pii<string> a = user.mail\n  string b = greet(user.name)\n}",
        "if (user?.mail == \"a@b.c\") {\n  Pii<string> a = user.mail\n  string b = greet(user.name)\n}",
    ]);
}

#[test]
fn what_was_tested_keeps_its_label() {
    FILE.assert_mistakes(vec![
        (
            "if (user?.mail != null) { string a = greet(«user.mail») }",
            labeled("string"),
            "if (user?.mail != null) { string a = greet(user.name) }",
        ),
        (
            "if (user?.mail == \"a@b.c\") { string a = greet(«user.mail») }",
            labeled("string"),
            "if (user?.mail == \"a@b.c\") { string a = greet(user.name) }",
        ),
    ]);
}
