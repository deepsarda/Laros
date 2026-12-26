//! "Nothing is taken apart where it's declared. A `{ title }` or `[a, b]` in a parameter's place, in
//! a function, a component or a lambda, is one error over it, and what stands after it, its type and
//! its default value, is part of the same mistake" (Language specification → Declarations → The order of
//! parts). The table there has `const { id, title } = t` and `const [a, b] = t`, "and with `let` or
//! `var`", whose one error stands at the names. What stands around either reads as it does around the
//! right text.

use laros_diagnostics::{Message, messages::S108};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_errors, assert_parse, at, diag};

/// Texts with `§` for one of the parameters.
const PARAMETERS: [(Entry, &str); 17] = [
    (
        Entry::File,
        "function number f(§) { return 1 }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function number f(§, number n) { return n }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function number f(number n, §) { return n }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "expose function number f(§, number n = 1) {\n  return n\n}\nnumber a = 1\n",
    ),
    (
        Entry::File,
        "function void f() {\n  function number g(§) { return 1 }\n  b()\n}\n",
    ),
    (
        Entry::File,
        "store S {\n  function void f(§) { g() }\n  number n = 1\n}\n",
    ),
    (
        Entry::File,
        "impl R {\n  function void f(§) { g() }\n  function void h() { g() }\n}\n",
    ),
    (Entry::Body, "b(l.map((§) => 1))\ny = 2\n"),
    (Entry::Body, "b(l.map((§) => ({ a: 1 })))\ny = 2\n"),
    (Entry::Body, "b(l.map((§) => <p>a</p>))\ny = 2\n"),
    (Entry::Body, "b(l.map((§, number i) => i), 2)\ny = 2\n"),
    (Entry::Body, "b(l.map((number i, §) => i), 2)\ny = 2\n"),
    (
        Entry::Body,
        "l.forEach((§) => {\n  g(1)\n  h(2)\n})\ny = 2\n",
    ),
    (
        Entry::Body,
        "l.forEach((§) => { g(1) }, { a: 1 }, [2])\ny = 2\n",
    ),
    (Entry::Body, "b({ a: 1 }, [2], (§) => 1)\ny = 2\n"),
    (
        Entry::Body,
        "for (Todo t of l.filter((§) => true)) { g(t) }\ny = 2\n",
    ),
    (
        Entry::Content,
        "<button on:click=@{(§) => g()}>a</button>\n<p>b</p>\n",
    ),
];

/// Headers of what shows markup, with `§` for one of the parameters, and the example that each gets: "each
/// name in it is a parameter of its own, so the advice is the header".
const HEADERS: [(&str, &str); 5] = [
    (
        "component Card(§) { <p>a</p> }\nnumber n = 1\n",
        "component Card(string title, number price)",
    ),
    (
        "component Card(number a, §, Markup children) {\n  <p>a</p>\n}\nnumber n = 1\n",
        "component Card(string title, number price)",
    ),
    (
        "page Post(§) { <p>a</p> }\nnumber n = 1\n",
        "page Post(string slug)",
    ),
    (
        "layout Main(§) { <p>a</p> }\nnumber n = 1\n",
        "layout Main(Markup children)",
    ),
    (
        "layout Main(number a, §) { <p>a</p> }\nnumber n = 1\n",
        "layout Main(Markup children)",
    ),
];

/// A value taken apart by its fields, and what follows it: names, defaults, renames, a rest, braces in
/// braces, the type after it, a default of the whole, and several lines.
const FIELDS: [(&str, &str); 26] = [
    ("{ title }", ""),
    ("{ title, onClick }", ""),
    ("{title,onClick}", ""),
    ("{ title = \"x\" }", ""),
    ("{ title = \"x\", count = 1, }", ""),
    ("{ tags = [], style = { a: 1 }, onDone = () => { } }", ""),
    ("{ count = f(1, 2) + 3 }", ""),
    ("{ title: t }", ""),
    ("{ title: t = \"x\", id }", ""),
    ("{ 0: first, 1: second }", ""),
    ("{ ...rest }", ""),
    ("{ title, ...rest }", ""),
    ("{ user: { name } }", ""),
    ("{ user: { name: { first = \"x\" }, ...others }, id }", ""),
    ("{ user: { name } = { name: \"x\" } }", ""),
    ("{ ids: [first, second] }", ""),
    ("{ title }", ": Props"),
    ("{ title = \"x\" }", ": Props"),
    ("{ title }", ": { title: string }"),
    ("{ title }", ": React.PropsWithChildren<{ title: string }>"),
    (
        "{ user: { name } }",
        ": { user: { name: string }; id?: number }",
    ),
    ("{ title }", ": Props<string> | null"),
    ("{ title, count }", " = {}"),
    ("{ title }", ": Props = { title: \"x\" }"),
    ("{\n  title,\n  count = 1,\n}", ""),
    (
        "{\n    user: {\n      name,\n    },\n    ...rest\n  }",
        ": {\n    user: User\n  }",
    ),
];

/// A list taken apart by its items, and what follows it.
const ITEMS: [(&str, &str); 9] = [
    ("[a, b]", ""),
    ("[a]", ""),
    ("[, b]", ""),
    ("[a = 1, b = \"x\"]", ""),
    ("[a, ...rest]", ""),
    ("[{ id }, [c, d]]", ""),
    ("[a, b]", ": number[]"),
    ("[a, b]", ": [string, number]"),
    ("[\n  a,\n  b,\n]", " = []"),
];

/// The one error over `parts`, which stand for a parameter and start at `start`.
fn apart(start: usize, parts: &str) -> Diag {
    let message: Message = if parts.starts_with('{') {
        S108::ParameterWithBraces {}.into()
    } else {
        S108::ParameterWithSquareBrackets {}.into()
    };
    diag(message, start..start + parts.len(), parts)
}

#[test]
fn a_parameter_taken_apart_is_one_error_over_it_wherever_a_parameter_goes() {
    let mut wrong = Vec::new();
    for place in PARAMETERS {
        for (parts, after) in FIELDS.iter().chain(&ITEMS) {
            let written = format!("{parts}{after}");
            wrong.extend(differs(place, &written, "Point p", |start| {
                apart(start, parts)
            }));
        }
    }
    assert_none(&wrong, PARAMETERS.len() * (FIELDS.len() + ITEMS.len()));
}

#[test]
fn the_parameters_of_a_component_a_page_or_a_layout_taken_apart_get_its_header_as_an_example() {
    let mut wrong = Vec::new();
    for (file, example) in HEADERS {
        for (parts, after) in FIELDS.iter().chain(&ITEMS) {
            let written = format!("{parts}{after}");
            wrong.extend(differs((Entry::File, file), &written, "Point p", |start| {
                let place = start..start + parts.len();
                diag(S108::Component { example }, place, parts)
            }));
        }
    }
    assert_none(&wrong, HEADERS.len() * (FIELDS.len() + ITEMS.len()));
}

/// "Is one error over it": each of a declaration's parameters is a mistake of its own.
#[test]
fn two_parameters_taken_apart_are_an_error_each() {
    let input = concat!(
        "function void f({ title = \"x\", user: { name } }: Props,\n  [a, b], number n) {\n",
        "  todos.map(({ id }) => <li>@{id}</li>)\n",
        "}\n",
        "record R { string s }\n",
    );
    let over = |written: &str| apart(at(input, written, 0).start, written);
    assert_errors(
        Entry::File,
        input,
        &[
            over("{ title = \"x\", user: { name } }"),
            over("[a, b]"),
            over("{ id }"),
        ],
    );
}

/// The brackets left open end where the list does, so they are the one mistake: "one mistake gives
/// one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors).
#[test]
fn brackets_left_open_among_parameters_are_part_of_the_one_error() {
    let places = [
        (
            Entry::File,
            "function void f(§ ) { g() }\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "function void f(number n, §) {\n  g()\n}\nrecord R { string s }\n",
        ),
    ];
    let left_open = ["{ title", "{ title, id", "{ title = \"x\"", "[a", "[a, b"];
    let mut wrong = Vec::new();
    for place in places {
        for written in left_open {
            wrong.extend(differs(place, written, "Point p", |start| {
                apart(start, written)
            }));
        }
    }
    assert_none(&wrong, places.len() * left_open.len());
}

/// Braces and brackets that are a value: alone, in parentheses, and beside a lambda.
#[test]
fn a_map_or_a_list_given_as_an_argument_is_a_value() {
    assert_parse(
        "maps_and_lists_as_arguments",
        Entry::Body,
        concat!(
            "f({ \"a\": 1 }, [1, 2])\n",
            "f({ a: 1 })\n",
            "f([a, b])\n",
            "f(({ \"a\": 1 }), ([1, 2]))\n",
            "f(({ a: b }))\n",
            "f(([a, b]))\n",
            "f({ a: b }, (Todo t) => t.id)\n",
            "f([a, b], () => 1)\n",
            "f(({ a: b }), (Todo t) => t.id)\n",
            "f(([a, b]), (Todo t) => t.id)\n",
            "f([a, b], { a: b }, (Todo t) => ({ a: t }), [a, b])\n",
            "number c = ([a, b]).length\n",
            "x = if (c) ({ a: b }) else ({ b: a })\n",
        ),
        &[],
    );
}

/// What a value of a variable is taken apart into, with a type after it or not.
const PARTS: [(&str, &str); 14] = [
    ("{ id }", ""),
    ("{ id, title }", ""),
    ("{ id: other, title = \"x\", }", ""),
    ("{ id, ...rest }", ""),
    ("{ user: { name } }", ""),
    ("{ id }", ": Todo"),
    ("{ a }", ": { a: Map<string, number> }"),
    ("{\n  id,\n  title,\n}", ""),
    ("[a]", ""),
    ("[a, b]", ""),
    ("[, b = 1]", ""),
    ("[a, ...rest]", ""),
    ("[a, b]", ": string[]"),
    ("[{ id }, [c, d]]", ""),
];

/// Where the value comes from: a name, a field, an item and a call.
const VALUES: [&str; 5] = ["t", "a.todo", "todos[0]", "load(1)", "await load()"];

/// Where a value is declared.
const PLACES: [(Entry, &str); 6] = [
    (Entry::File, "§\nrecord R { string s }\n"),
    (Entry::File, "number n = 1\n§\n"),
    (
        Entry::File,
        "function void f() {\n  §\n  g()\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "if (a) { § }\ny = 2\n"),
    (Entry::Body, "f(() => {\n  §\n  g()\n})\n"),
];

/// "Laros doesn't take a value apart into several names", at the parts, whatever the value is.
#[test]
fn a_variable_taken_apart_is_one_error_over_its_parts() {
    let words = ["const", "let", "var"];
    let mut wrong = Vec::new();
    for place in PLACES {
        for word in words {
            for (parts, ty) in PARTS {
                for value in VALUES {
                    let written = format!("{word} {parts}{ty} = {value}");
                    wrong.extend(differs(place, &written, "number a = 1", |start| {
                        let start = start + word.len() + 1;
                        let message: Message = if parts.starts_with('{') {
                            S108::Braces {}.into()
                        } else {
                            S108::SquareBrackets {}.into()
                        };
                        diag(message, start..start + parts.len(), parts)
                    }));
                }
            }
        }
    }
    let all = PLACES.len() * words.len() * PARTS.len() * VALUES.len();
    assert_none(&wrong, all);
}

/// "Every name in such a declaration counts as declared."
#[test]
fn the_trees_of_variables_taken_apart() {
    let input = concat!(
        "const { id, title: heading } = todo\n",
        "let [a, ...rest]: string[] = load()\n",
        "number n = 1\n",
    );
    let braces = "{ id, title: heading }";
    let checked = assert_parse(
        "variables_taken_apart",
        Entry::Body,
        input,
        &[
            diag(S108::Braces {}, at(input, braces, 0), braces),
            diag(
                S108::SquareBrackets {},
                at(input, "[a, ...rest]", 0),
                "[a, ...rest]",
            ),
        ],
    );
    let declared: Vec<_> = checked
        .root()
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::NAME_DEF)
        .map(|name| name.text().to_string())
        .collect();
    assert_eq!(declared, ["id", "heading", "a", "rest", "n"]);
}
