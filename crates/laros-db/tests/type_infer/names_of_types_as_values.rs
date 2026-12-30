//! `Admin a = Admin`: "A type that nothing provides is no value" (Language specification → Expressions → Type names as
//! values). The error is at the name alone, and says how a value of that type is written.

use laros_diagnostics::messages::{T010, T014};
use laros_diagnostics::{Message, NoteId};

use crate::rows_in_a_project::{InProject, assert_files};

/// The declarations that the rows of every place use.
const TYPES: &str = "\
record Admin { string name; number age = 3 }
record Staff { string name }
record Guest {}
newtype UserId(string)
union Shape = Circle(number radius) | Square
union Person = type Staff | type Guest
union Plan = Free | Pro
union Post = Draft | Published
impl Admin { function string label() { return self.name } }
impl Shape { function number area() { return 2 } }
";

fn record(name: &str) -> Message {
    T010::RecordForAValue { name }.into()
}

fn newtype(name: &str) -> Message {
    T010::NewtypeForAValue { name }.into()
}

fn union(name: &str, cases: &[&str]) -> Message {
    let cases = NoteId::Names.with(cases.iter().copied());
    T010::UnionForAValue { name, cases }.into()
}

fn of_the_library(name: &str) -> Message {
    T010::TypeForAValue { name }.into()
}

/// Checks lines of a function, each with what's said at its mark, and the line that the help leads to.
#[track_caller]
fn assert_in_a_function(rows: Vec<(&str, Message, &str)>) {
    let before = format!(
        "{TYPES}function void takes(Admin admin) {{ log.info(\"seen\", name: admin.name) }}
function void show(Admin admin, Person person, Shape shape, Post post, Instant at, Instant start) {{"
    );
    let in_show = InProject {
        path: "lib/a.server.lr",
        item: "show",
        before: &before,
        after: "}",
        beside: &[],
        without_a_type: &[],
    };
    let rows = rows.into_iter();
    in_show.assert_mistakes(
        rows.map(|(row, says, right)| (row, says.into(), right))
            .collect(),
    );
}

/// `Staff` has a field, and `Guest` has none: "a record with no fields is written by its name alone".
#[test]
fn a_record_behind_its_unions_name_is_a_value_only_without_fields() {
    let right = "Person a = Person.Guest";
    assert_in_a_function(vec![
        ("Person a = «Person.Staff»", record("Staff"), right),
        (
            "List<Person> all = [Guest, «Person.Staff»]",
            record("Staff"),
            "List<Person> all = [Person.Guest, Staff { name: \"Asha\" }]",
        ),
    ]);
}

#[test]
fn a_record_is_made_with_its_fields_in_each_place_where_a_value_goes() {
    let rows = [
        ("Admin a = «Admin»", "Admin a = Admin { name: \"Asha\" }"),
        (
            "string a = «Admin»",
            "string a = Admin { name: \"Asha\" }.name",
        ),
        ("takes(«Admin»)", "takes(Admin { name: \"Asha\" })"),
        (
            "List<Admin> all = [«Admin»]",
            "List<Admin> all = [Admin { name: \"Asha\" }]",
        ),
        (
            "Map<string, Admin> all = { \"a\": «Admin» }",
            "Map<string, Admin> all = { \"a\": Admin { name: \"Asha\" } }",
        ),
        ("string a = \"@{«Admin»}\"", "string a = \"@{admin.name}\""),
        (
            "function Admin made() { return «Admin» }",
            "function Admin made() { return Admin { name: \"Asha\" } }",
        ),
        // In front of a `.`, with a member that a value of it has.
        ("string a = «Admin».name", "string a = admin.name"),
        ("string? a = «Admin»?.name", "string? a = admin.name"),
        ("string a = «Admin».label()", "string a = admin.label()"),
        (
            "Admin a = «Admin».with(name: \"Ravi\")",
            "Admin a = admin.with(name: \"Ravi\")",
        ),
    ];
    assert_in_a_function(
        rows.map(|(row, right)| (row, record("Admin"), right))
            .into(),
    );
    // Whether a value is one.
    let is_staff = "if (person is Staff) { log.info(\"seen\") }";
    assert_in_a_function(vec![
        (
            "if (person == «Staff») { log.info(\"seen\") }",
            record("Staff"),
            is_staff,
        ),
        (
            "if («Staff») { log.info(\"seen\") }",
            record("Staff"),
            is_staff,
        ),
        // One without fields is its own value.
        ("Staff s = «Staff»", record("Staff"), "Guest g = Guest"),
        ("Person p = «Staff»", record("Staff"), "Person p = Guest"),
        (
            "boolean same = person == «Staff»",
            record("Staff"),
            "boolean same = person == Guest",
        ),
    ]);
}

#[test]
fn a_newtype_is_made_of_what_it_holds_and_a_union_by_one_of_its_cases() {
    let shape = || union("Shape", &["Circle", "Square"]);
    assert_in_a_function(vec![
        (
            "UserId id = «UserId»",
            newtype("UserId"),
            "UserId id = UserId(\"u_1\")",
        ),
        (
            "string id = «UserId».value",
            newtype("UserId"),
            "string id = UserId(\"u_1\").value",
        ),
        ("Shape s = «Shape»", shape(), "Shape s = Shape.Square"),
        (
            "boolean same = shape == «Shape»",
            shape(),
            "boolean same = shape == Shape.Square",
        ),
        (
            "List<Shape> all = [«Shape», Shape.Square]",
            shape(),
            "List<Shape> all = [Shape.Circle(2), Shape.Square]",
        ),
        (
            "number n = «Shape».area()",
            shape(),
            "number n = Shape.Square.area()",
        ),
        (
            "Shape s = match (shape) { Circle(r) => «Shape»; Square => shape }",
            shape(),
            "Shape s = match (shape) { Circle(r) => Square; Square => shape }",
        ),
        (
            "Person p = «Person»",
            union("Person", &["Staff", "Guest"]),
            "Person p = Guest",
        ),
        // The library has a type called `Draft` too, and the case is meant.
        (
            "Post p = «Post»",
            union("Post", &["Draft", "Published"]),
            "Post p = Draft",
        ),
        (
            "boolean same = post == «Post»",
            union("Post", &["Draft", "Published"]),
            "boolean same = post == Draft",
        ),
    ]);
}

#[test]
fn a_type_of_the_library_is_no_value_either() {
    let days = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ];
    assert_in_a_function(vec![
        (
            "Instant a = «Instant»",
            of_the_library("Instant"),
            "Instant a = at",
        ),
        (
            "boolean same = at == «Instant»",
            of_the_library("Instant"),
            "boolean same = at == start",
        ),
        (
            "List<number> all = «List»",
            of_the_library("List"),
            "List<number> all = [1]",
        ),
        (
            "string a = «string»",
            of_the_library("string"),
            "string a = \"Asha\"",
        ),
        (
            "Response a = «Response»",
            of_the_library("Response"),
            "Response a = Response(404)",
        ),
        (
            "Weekday a = «Weekday»",
            union("Weekday", &days),
            "Weekday a = Weekday.Monday",
        ),
    ]);
}

#[test]
fn a_constant_the_default_of_a_field_and_a_test_have_the_same_error() {
    let rows = [
        (
            "Admin standard = «Admin»",
            record("Admin"),
            "Admin standard = Admin { name: \"Asha\" }",
        ),
        (
            "record Box { Plan plan = «Plan» }",
            union("Plan", &["Free", "Pro"]),
            "record Box { Plan plan = Free }",
        ),
        (
            "test \"named\" { Admin a = «Admin»; assert a.name == \"Asha\" }",
            record("Admin"),
            "test \"named\" { Admin a = Admin { name: \"Asha\" }; assert a.name == \"Asha\" }",
        ),
        (
            "test \"named\" { assert «Admin».name == \"Asha\" }",
            record("Admin"),
            "test \"named\" { assert Admin { name: \"Asha\" }.name == \"Asha\" }",
        ),
    ];
    let of = |line: &str| format!("{TYPES}{line}\n");
    let files: Vec<_> = rows
        .into_iter()
        .flat_map(|(wrong, says, right)| [(of(wrong), vec![says]), (of(right), vec![])])
        .collect();
    let files = files.iter();
    assert_files(
        &[],
        files
            .map(|(text, says)| ("lib/a.lr", text.as_str(), says.clone()))
            .collect(),
    );
}

/// Where the value has no such member either, that's the error, and nothing is said about the type.
#[test]
fn a_member_that_no_value_of_the_type_has_is_the_only_error() {
    let no_member = |ty, name| T014::NoSuchMember { ty, name }.into();
    let (ty, name, near) = ("Admin", "nam", "name");
    assert_in_a_function(vec![
        (
            "string a = «Admin.nam»",
            T014::Near { ty, name, near }.into(),
            "string a = admin.name",
        ),
        (
            "UserId id = «UserId.parse»(\"u_1\")",
            no_member("UserId", "parse"),
            "UserId id = UserId(\"u_1\")",
        ),
        (
            "Instant a = «Instant.now»()",
            T014::ForeignGuidance {
                owner: "Instant",
                foreign: "now",
                guidance: "To get the current time, write `time.now()`",
            }
            .into(),
            "Instant a = time.now()",
        ),
        (
            "Duration a = «Duration.seconds»",
            no_member("Duration", "seconds"),
            "Duration a = 5s",
        ),
    ]);
}
