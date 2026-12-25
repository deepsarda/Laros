//! JavaScript's rest parameter, `...rest`, gathers the arguments left over. Laros has none, "one
//! mistake gives one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors),
//! and a list takes what it gathers: `List<string> rest`. So it's one error over the parameter, in
//! every list of parameters, whose advice has the type that's written.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S068},
};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Texts with `§` for a parameter, in each list that has some.
const LISTS: [(Entry, &str); 15] = [
    (
        Entry::File,
        "function void f(§) { g() }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function void f(number a, §) {\n  g()\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function void f(\n  number a,\n  §,\n) {\n  g()\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "record R { }\nimpl R {\n  function void f(§) { g() }\n  function void h() { }\n}\n",
    ),
    (
        Entry::File,
        "component Card(§) { <p>a</p> }\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "component Card(string title, §) uses Cart {\n  <p>a</p>\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "page Home(string id, §) { <p>a</p> }\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "layout Frame(Markup children, §) { <p>@{children}</p> }\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "union U = One(§) | Two(number a) | Three\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "union U = One | Two(number a, §)\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "interface I {\n  function void f(§)\n  function void g(number a, §)\n}\nnumber n = 1\n",
    ),
    (Entry::Body, "l.map((§) => 1)\ny = 2\n"),
    (Entry::Body, "l.map((number a, §) => { g(a) })\ny = 2\n"),
    (Entry::Body, "x = (§) => {\n  g()\n}\ny = 2\n"),
    (Entry::Body, "x = (\n  number a,\n  §,\n) => g()\ny = 2\n"),
];

/// Rest parameters, and the list each of them is in Laros.
const RESTS: [(&str, &str); 17] = [
    ("...rest", "List<string> rest"),
    ("...others", "List<string> others"),
    ("...rest: number[]", "List<number> rest"),
    ("...rest: string[]", "List<string> rest"),
    ("...rest: Array<Todo>", "List<Todo> rest"),
    ("...rest: Todo[]", "List<Todo> rest"),
    ("...rest: List<number>", "List<number> rest"),
    ("...rest: number[][]", "List<List<number>> rest"),
    ("...rest: (string | null)[]", "List<string?> rest"),
    // The type of what it gathers, as in the languages that write one of an item.
    ("...rest: number", "List<number> rest"),
    // Laros has no type for any value, so what it holds is for the person to say.
    ("...rest: any[]", "List<…> rest"),
    ("...rest: any", "List<…> rest"),
    ("...rest: Array<any>", "List<…> rest"),
    ("...rest: unknown[]", "List<…> rest"),
    ("...rest: object[]", "List<…> rest"),
    // What it takes apart has no name for all of it.
    ("...[a, b]", "List<string> items"),
    ("...[a = 1, b]", "List<string> items"),
];

/// Java's, whose type comes first and has the dots. They stand in a declaration's parameters.
const RESTS_OF_JAVA: [(&str, &str); 5] = [
    ("number... rest", "List<number> rest"),
    ("String... rest", "List<string> rest"),
    ("Todo... rest", "List<Todo> rest"),
    ("Object... rest", "List<…> rest"),
    ("any... rest", "List<…> rest"),
];

/// The one error over `written`, which starts at `start`.
fn no_rest(start: usize, written: &str, list: &str) -> Diag {
    diag(
        S068 {
            fix: NoteId::TakeAList.with([list]),
        },
        start..start + written.len(),
        written,
    )
}

/// `list` with a type for the person to say, so that it's valid.
fn with_a_type(list: &str) -> String {
    list.replace('…', "string")
}

#[test]
fn a_rest_parameter_is_one_error_over_it_that_writes_a_list() {
    let mut wrong = Vec::new();
    for (entry, text) in LISTS {
        // An interface's two functions take turns.
        let places: Vec<String> = match text.matches('§').count() {
            1 => vec![text.to_owned()],
            _ => vec![
                text.replacen("(§)", "(string s)", 1),
                text.replace(", §", ""),
            ],
        };
        for place in &places {
            for (written, list) in RESTS {
                wrong.extend(differs(
                    (entry, place),
                    written,
                    &with_a_type(list),
                    |start| no_rest(start, written, list),
                ));
            }
        }
    }
    assert_none(&wrong, (LISTS.len() + 1) * RESTS.len());
}

/// The lists of declarations, with one place for a parameter.
fn lists_of_declarations() -> impl Iterator<Item = &'static (Entry, &'static str)> {
    LISTS
        .iter()
        .filter(|(entry, text)| matches!(entry, Entry::File) && text.matches('§').count() == 1)
}

#[test]
fn a_type_with_three_dots_and_a_name_is_the_same_error() {
    let mut wrong = Vec::new();
    for place in lists_of_declarations() {
        for (written, list) in RESTS_OF_JAVA {
            wrong.extend(differs(*place, written, &with_a_type(list), |start| {
                no_rest(start, written, list)
            }));
        }
    }
    let all = lists_of_declarations().count() * RESTS_OF_JAVA.len();
    assert_none(&wrong, all);
}

/// It has a place in the list like any other parameter, so the ones after it are read.
#[test]
fn a_parameter_after_a_rest_parameter_is_read() {
    let mut wrong = Vec::new();
    let places = [
        (
            Entry::File,
            "function void f(§, number a, string b) { g() }\nnumber n = 1\n",
        ),
        (
            Entry::File,
            "component Card(§, string title) { <p>a</p> }\nnumber n = 1\n",
        ),
        (Entry::Body, "l.map((§, number a) => a)\ny = 2\n"),
    ];
    for place in places {
        for (written, list) in RESTS {
            wrong.extend(differs(place, written, &with_a_type(list), |start| {
                no_rest(start, written, list)
            }));
        }
    }
    assert_none(&wrong, places.len() * RESTS.len());
}

/// With nothing after them the dots gather nothing: a parameter is missing in their place.
#[test]
fn three_dots_alone_in_a_declarations_list_are_a_missing_parameter() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for place in lists_of_declarations() {
        count += 1;
        wrong.extend(differs(*place, "...", "string s", |start| {
            diag(
                S020 {
                    expected: NoteId::AType,
                    found: NoteId::Quoted.with(["..."]),
                    fix: NoteId::AddHere.with([NoteId::AType]),
                },
                start..start + 3,
                "...",
            )
        }));
    }
    assert_none(&wrong, count);
}

#[test]
fn the_trees_of_rest_parameters() {
    let input = concat!(
        "function void f(number a, ...rest: number[]) { g(rest) }\n",
        "component Card(...[a, b]) { <p>@{a}</p> }\n",
        "union U = One(...items: Array<Todo>) | Two\n",
        "interface I { function void f(...rest) }\n",
        "function void h() { l.map((number a, ...others) => others) }\n",
    );
    let error = |written: &str, list: &str| no_rest(at(input, written, 0).start, written, list);
    let checked = assert_parse(
        "rest_parameters",
        Entry::File,
        input,
        &[
            error("...rest: number[]", "List<number> rest"),
            error("...[a, b]", "List<string> items"),
            error("...items: Array<Todo>", "List<Todo> items"),
            no_rest(
                at(input, "(...rest)", 0).start + 1,
                "...rest",
                "List<string> rest",
            ),
            error("...others", "List<string> others"),
        ],
    );
    assert_eq!(checked.root().children().count(), 5);
    assert_eq!(checked.count(SyntaxKind::PARAM), 2);
}
