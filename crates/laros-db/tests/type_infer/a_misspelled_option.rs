//! An argument with a slip in its name: one error, at the name, with the parameter that has no argument yet and looks
//! most like it, and a quick fix that writes that one.
//! Where none looks like it, the error lists all that have no argument yet.

use laros_diagnostics::messages::T015;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
newtype NoteId(string)
union Shown = Broken(string why) | Hidden
function string pad(string text, number length = 2, string fill = \" \") { return text }
function string stamp() { return \"now\" }
function void show(List<string> names, string title) {",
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

fn nothing_by_name(callee: &'static str, name: &'static str) -> Says {
    T015::NothingByName { callee, name }.into()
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
        // One without a default can go by its name too.
        (
            "string a = pad(«value»: \"x\")",
            unknown("pad", "value", "`text`, `length:` and `fill:`"),
            "string a = pad(text: \"x\")",
        ),
        // The value in front of the `.` is passed already.
        (
            "string a = title.replaceAll(\"-\", «by»: \" \")",
            unknown("replaceAll", "by", "`with:`"),
            "string a = title.replaceAll(\"-\", with: \" \")",
        ),
        (
            "NoteId id = NoteId(«id»: \"1\")",
            unknown("NoteId", "id", "`value`"),
            "NoteId id = NoteId(value: \"1\")",
        ),
        (
            "Shown note = Broken(«reason»: \"torn\")",
            unknown("Broken", "reason", "`why`"),
            "Shown note = Broken(why: \"torn\")",
        ),
    ]);
}

#[test]
fn a_name_where_nothing_is_left_to_pass_names_none() {
    IN_SHOW.assert_mistakes(vec![
        (
            "string a = stamp(«zone»: \"utc\")",
            nothing_by_name("stamp", "zone"),
            "string a = stamp()",
        ),
        (
            "string a = pad(\"x\", length: 5, fill: \"-\", «side»: \"left\")",
            nothing_by_name("pad", "side"),
            "string a = pad(\"x\", length: 5, fill: \"-\")",
        ),
        (
            "string a = title.replaceAll(\"-\", with: \" \", «limit»: 1)",
            nothing_by_name("replaceAll", "limit"),
            "string a = title.replaceAll(\"-\", with: \" \")",
        ),
        (
            "Shown note = Hidden(«why»: \"torn\")",
            nothing_by_name("Hidden", "why"),
            "Shown note = Hidden",
        ),
    ]);
}

#[test]
fn a_long_list_of_parameters_ends_with_how_many_more_there_are() {
    const LABEL: InProject<'static> = InProject {
        before: "\
function string label(
  string name, string street, string town, string code, string country,
  string? company = null, string? floor = null, string? door = null, string? phone = null,
  string? email = null, string? note = null, boolean fragile = false,
) { return name }
function void show() {",
        ..IN_SHOW
    };
    let ten = "`town`, `code`, `country`, `company:`, `floor:`, `door:`, `phone:`, `email:`, `note:` and `fragile:`";
    let twelve = "`name`, `street`, `town`, `code`, `country`, `company:`, `floor:`, `door:`, `phone:`, `email:` and 2 more";
    let right = "string a = label(\"Asha\", \"Hill Road 1\", \"Pune\", \"411001\", \"India\")";
    LABEL.assert_mistakes(vec![
        (
            "string a = label(\"Asha\", \"Hill Road 1\", «weight»: 2)",
            unknown("label", "weight", ten),
            right,
        ),
        (
            "string a = label(«weight»: 2)",
            unknown("label", "weight", twelve),
            right,
        ),
    ]);
}
