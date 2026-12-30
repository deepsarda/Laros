//! An argument with a slip in its name: one error, at the name, with the parameter that has no argument yet and looks
//! most like it, and a quick fix that writes that one.

use laros_diagnostics::messages::T015;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
function string pad(string text, number length = 2, string fill = \" \") { return text }
function void show(List<string> names) {",
    after: "}",
    beside: &[],
    without_a_type: &[],
};

/// A database function behind the row, with a tag to name.
const READ: InProject<'static> = InProject {
    path: "db/orders.lr",
    item: "count",
    before: "newtype OrderId(string)\ntag Orders(OrderId id)",
    after: "function number count(OrderId id) { return 1 }",
    beside: &[],
    without_a_type: &[],
};

fn near(callee: &'static str, name: &'static str, near: &'static str) -> Says {
    T015::NearArgName { callee, name, near }.into()
}

fn unknown(callee: &'static str, name: &'static str, left: &'static str) -> Says {
    T015::UnknownArgName { callee, name, left }.into()
}

#[test]
fn a_misspelled_name_is_mended_to_the_one_that_it_looks_like() {
    IN_SHOW.assert_mended(vec![
        (
            "string a = pad(\"x\", «lenght»: 5)",
            near("pad", "lenght", "length"),
            "string a = pad(\"x\", length: 5)",
        ),
        // The parameter that has to be there isn't said to be missing, too.
        (
            "string a = pad(«txt»: \"x\")",
            near("pad", "txt", "text"),
            "string a = pad(text: \"x\")",
        ),
        (
            "List<string> a = names.sorted(«descendin»: true)",
            near("sorted", "descendin", "descending"),
            "List<string> a = names.sorted(descending: true)",
        ),
    ]);
    READ.assert_mended(vec![(
        "@reads(Orders(«ide»: id))",
        near("Orders", "ide", "id"),
        "@reads(Orders(id: id))",
    )]);
}

#[test]
fn a_name_like_none_of_those_that_are_left_names_them_all() {
    IN_SHOW.assert_mistakes(vec![
        (
            "string a = pad(\"x\", «whatever»: 5)",
            unknown("pad", "whatever", "`length:` and `fill:`"),
            "string a = pad(\"x\", fill: \"-\")",
        ),
        (
            "string a = pad(\"x\", length: 5, «lenght»: 5)",
            unknown("pad", "lenght", "`fill:`"),
            "string a = pad(\"x\", length: 5, fill: \"-\")",
        ),
    ]);
}
