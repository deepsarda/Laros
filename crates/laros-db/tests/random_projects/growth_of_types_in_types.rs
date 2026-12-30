//! Types that hold others for many levels: each level the next one twice, or the next one with twice as many parts.
//! Whether one fits another is asked of what both hold, so each level more would take twice the time if nothing kept
//! what's been asked already (Compiler → 11. Type checking → The fits test, and the conversions it records). And a type
//! with twice as many parts takes twice the time to print, unless there's a limit.

use laros_base::FilePath;
use laros_db::{ItemId, LarosDb, file_items, front_end_diagnostics, infer};
use laros_diagnostics::Code;
use laros_test_support::fuzz::growth::{Shape, Text, assert_linear};

/// A project's text: each line is one of the file whose name it starts with, up to the `|`. `7+1` is the next level's
/// number, and a `#` in the lines behind the levels is the last one's.
const fn project(name: &'static str, [before, open, after]: [&'static str; 3]) -> Shape {
    Shape {
        name,
        levels: 0,
        before,
        open,
        middle: "",
        close: "",
        after,
    }
}

const ROWS_OF_A_PACKAGE: &str = r#"a|import { Row0 } from "kit"
a|function Mine0 f(Row0 row) { return row }
kit|{"exports": {".": {"Row0": {"type": {"named": {"name": "Row0"}}}}}, "types": {
"#;

const ROWS_FOR_A_PACKAGE: &str = r#"a|import { Row0 } from "kit"
a|function Row0 f(Mine0 mine) { return mine }
kit|{"exports": {".": {"Row0": {"type": {"named": {"name": "Row0"}}}}}, "types": {
"#;

const TWO_FIELDS: &str = r#"a|record Mine# { Mine#+1 a; Mine#+1 b }
kit|"Row#": {"fields": [{"name": "a", "type": {"named": {"name": "Row#+1"}}}, {"name": "b", "type": {"named": {"name": "Row#+1"}}}]},
"#;

const TWO_MEMBERS: &str = r##"a|union Mine# = type A# | type B#
a|record A# { Mine#+1 next }
a|record B# { Mine#+1 next }
kit|"Row#": {"fields": [{"name": "next", "type": {"union": [{"named": {"name": "Row#+1"}}, {"named": {"name": "Other#+1"}}]}}]},
kit|"Other#": {"fields": [{"name": "next", "type": {"union": [{"named": {"name": "Row#+1"}}, {"named": {"name": "Other#+1"}}]}}]},
"##;

/// Each step has twice as many parts as the one before it, so past the twelfth they're too many.
const TWICE_THE_PARTS: &str = "a|record P#<T> { P#+1<Two<T, T>> next }\n";
const TWO: &str = "a|record Two<A, B> { A a; B b }\n";

const fn steps(name: &'static str, [middle, close, after]: [&'static str; 3]) -> Shape {
    Shape {
        name,
        levels: 0,
        before: TWO,
        open: TWICE_THE_PARTS,
        middle,
        close,
        after,
    }
}

/// Each with its one error, or none.
const PROJECTS: [(Shape, Option<Code>); 10] = [
    (
        project(
            "a package's records that hold the next one twice, for records of the project",
            [
                ROWS_OF_A_PACKAGE,
                TWO_FIELDS,
                "a|record Mine# { string id }\nkit|\"Row#\": {\"fields\": [{\"name\": \"id\", \"type\": \"string\"}]}}}\n",
            ],
        ),
        None,
    ),
    (
        project(
            "records of the project that hold the next one twice, for a package's",
            [
                ROWS_FOR_A_PACKAGE,
                TWO_FIELDS,
                "a|record Mine# { string id }\nkit|\"Row#\": {\"fields\": [{\"name\": \"id\", \"type\": \"string\"}]}}}\n",
            ],
        ),
        None,
    ),
    (
        project(
            "a package's records that hold a union of the next two, for unions of the project",
            [
                ROWS_OF_A_PACKAGE,
                TWO_MEMBERS,
                "a|union Mine# = type A# | type B#\na|record A# { string id }\na|record B# { string name }\nkit|\"Row#\": {\"fields\": [{\"name\": \"id\", \"type\": \"string\"}]},\nkit|\"Other#\": {\"fields\": [{\"name\": \"name\", \"type\": \"string\"}]}}}\n",
            ],
        ),
        None,
    ),
    (
        project(
            "a package's records that hold a union of the next two, and don't fit in the last",
            [
                ROWS_OF_A_PACKAGE,
                TWO_MEMBERS,
                "a|union Mine# = type A# | type B#\na|record A# { number id }\na|record B# { number name }\nkit|\"Row#\": {\"fields\": [{\"name\": \"id\", \"type\": \"string\"}]},\nkit|\"Other#\": {\"fields\": [{\"name\": \"name\", \"type\": \"string\"}]}}}\n",
            ],
        ),
        Some(Code::T010),
    ),
    (
        project(
            "unions that share the next two, for a text",
            [
                "a|function Mine0 f(string text) { return text }\n",
                "a|union Mine# = type Mine#+1 | type Other#+1\na|union Other# = type Mine#+1 | type Other#+1\n",
                "a|record Last { string id }\na|union Mine# = type Last\na|union Other# = type Last\n",
            ],
        ),
        Some(Code::T010),
    ),
    (
        steps(
            "a type with twice the parts at each step, shown in an error",
            [
                "a|record P#<T> { number id }\na|function number f(P0<string> p) { return p",
                ".next",
                " }\n",
            ],
        ),
        Some(Code::T010),
    ),
    (
        steps(
            "a field behind types with twice the parts at each step",
            [
                "a|record P#<T> { number id }\na|function number f(P0<string> p) { return p",
                ".next",
                ".id }\n",
            ],
        ),
        None,
    ),
    (
        steps(
            "two values of a type with twice the parts at each step",
            [
                "a|record P#<T> { number id }\na|function boolean f(P0<string> p, P0<string> q) { return p == q }\n",
                "",
                "",
            ],
        ),
        None,
    ),
    (
        project(
            "a package's records, for records with twice the parts at each step",
            [
                r#"a|import { Row0 } from "kit"
a|record Two<A, B> { A a; B b }
a|function P0<string> f(Row0 row) { return row }
kit|{"exports": {".": {"Row0": {"type": {"named": {"name": "Row0"}}}}}, "types": {
"#,
                r#"a|record P#<T> { P#+1<Two<T, T>> a; P#+1<Two<T, T>> b }
kit|"Row#": {"fields": [{"name": "a", "type": {"named": {"name": "Row#+1"}}}, {"name": "b", "type": {"named": {"name": "Row#+1"}}}]},
"#,
                "a|record P#<T> { string id }\nkit|\"Row#\": {\"fields\": [{\"name\": \"id\", \"type\": \"string\"}]}}}\n",
            ],
        ),
        None,
    ),
    (
        Shape {
            name: "calls in one another that each give twice the parts",
            levels: 1,
            before: "a|record Two<A, B> { A a; B b }\na|function Two<T, T> pair<T>(T it) { return Two { a: it, b: it } }\na|function number f() { return ",
            open: "pair(",
            middle: "1",
            close: ")",
            after: " }\n",
        },
        Some(Code::T010),
    ),
];

/// `text` with the next number in place of `7+1`, and the last one in place of each `#` that's left.
pub(crate) fn numbered(text: &str) -> String {
    let mut parts = text.split("+1");
    let mut written = parts.next().unwrap_or_default().to_owned();
    let mut last = 0;
    for part in parts {
        let number = written.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        let next = written[number..].parse::<usize>().expect("a number") + 1;
        last = last.max(next);
        written.replace_range(number.., &next.to_string());
        written += part;
    }
    written.replace('#', &last.to_string())
}

/// The two files of the project `text`: its own, and the saved types of the package `kit`.
fn files(text: &str) -> [String; 2] {
    let mut files = [String::new(), String::new()];
    for line in numbered(text).lines() {
        let (file, code) = line.split_once('|').expect("a file's name");
        let of_file = &mut files[usize::from(file == "kit")];
        *of_file += code;
        of_file.push('\n');
    }
    files
}

/// The errors in the file of the project `text`, and in the types of its function.
fn errors(text: &str) -> Vec<Code> {
    let [own, kit] = files(text);
    let mut db = LarosDb::new();
    let path = FilePath::new("lib/a.lr").expect("a valid path");
    db.set_file(path.clone(), own);
    if !kit.is_empty() {
        db.set_file(
            FilePath::new(".laros/npm/kit.json").expect("a valid path"),
            kit,
        );
    }
    let file = db.laros_file(&path).expect("a Laros file");
    let mut errors: Vec<Code> = front_end_diagnostics(&db, file)
        .iter()
        .map(|error| error.code())
        .collect();
    let items = file_items(&db, file);
    let function = items
        .all_items()
        .find(|item| {
            item.key
                .name
                .ident()
                .is_some_and(|name| name.as_str() == "f")
        })
        .expect("the function");
    let inferred = infer(&db, ItemId::new(&db, function.key.clone()));
    errors.extend(inferred.diagnostics.iter().map(|error| error.code()));
    errors
}

#[test]
fn comparing_types_that_hold_the_next_one_twice_takes_time_linear_in_their_levels() {
    for (project, error) in &PROJECTS {
        assert_eq!(
            errors(&Text::from(project).text(3)),
            Vec::from_iter(*error),
            "{project:?}"
        );
    }
    assert_linear(
        "comparing types that hold others",
        &PROJECTS.map(|(project, _)| project),
        |text| {
            let _ = errors(text);
        },
    );
}
