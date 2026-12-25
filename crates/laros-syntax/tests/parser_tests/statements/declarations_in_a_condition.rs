//! `if (let user = find())` is the row of Expressions, rule 2, whose advice is "the declaration on
//! the line above, and a test of its variable" (Language specification → Expressions). It's one
//! error, from the declaration to the end of its value, and what the condition decides still reads.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error over the declaration `text` of `name`, which starts at `start`.
pub(crate) fn no_declaration(start: usize, text: &str, name: &str) -> Diag {
    diag(
        Code::S176,
        start..start + text.len(),
        text,
        "a condition can't declare a variable",
        &format!("Declare `{name}` on the line above, and test it here."),
    )
}

/// Each declaration, and the name it declares.
const DECLARATIONS: [(&str, &str); 15] = [
    ("let a = f()", "a"),
    ("const user = f(1).b", "user"),
    ("var a = \"b\"", "a"),
    ("let a: Todo = f()", "a"),
    ("let a = f() != null", "a"),
    ("number a = f()", "a"),
    ("string line = f()", "line"),
    ("boolean a = b == c", "a"),
    ("Todo a = Todo { b: 1 }", "a"),
    ("Todo? a = f()", "a"),
    ("List<Todo> a = [f()]", "a"),
    ("b.Todo a = f()", "a"),
    ("mut number a = 1", "a"),
    ("Todo a =\n    f()", "a"),
    ("a := f()", "a"),
];

/// Every condition, with `§` for the declaration.
const CONDITIONS: [(Entry, &str); 13] = [
    (Entry::Body, "if (§) { d() }\nz = 1\n"),
    (Entry::Body, "if (§) {\n  d()\n} else {\n  e()\n}\nz = 1\n"),
    (Entry::Body, "while (§) { d() }\nz = 1\n"),
    (Entry::Body, "if (c && §) { d() }\nz = 1\n"),
    (Entry::Body, "if (c) { d() } else if (§) { e() }\nz = 1\n"),
    (Entry::Body, "x = if (§) 1 else 2\nz = 1\n"),
    (Entry::Body, "x = if (c) 1 else if (§) 2 else 3\nz = 1\n"),
    (Entry::Body, "f(() => { while (§) { d() } }, 1)\nz = 1\n"),
    (Entry::Content, "@if (§) { <p>x</p> }\n<i>z</i>\n"),
    (
        Entry::Content,
        "@if (c) { <p>x</p> } else if (§) { <p>y</p> } else { <p>w</p> }\n<i>z</i>\n",
    ),
    (
        Entry::Content,
        "<p class=@{if (§) \"c\" else \"d\"}>x</p>\n<i>z</i>\n",
    ),
    (
        Entry::File,
        "function void g() {\n  if (§) { return }\n  d()\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "component C() {\n  <div>@if (§) { <p>x</p> }</div>\n}\nrecord Below { string s }\n",
    ),
];

#[test]
fn a_declaration_in_a_condition_is_one_error_over_it_and_the_rest_reads_as_with_a_test() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for condition in CONDITIONS {
        for (text, name) in DECLARATIONS {
            all += 1;
            let test = format!("{name} != null");
            wrong.extend(differs(condition, text, &test, |start| {
                no_declaration(start, text, name)
            }));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_declarations_in_conditions() {
    let input = concat!(
        "if (let user = find(1)) { greet(user) } else { b() }\n",
        "while (string line = next()) {\n  log(line)\n}\n",
        "x = if (c && Todo? t = first(l)) t.title else \"\"\n",
        "z = 1\n",
    );
    let error = |text: &str, name| no_declaration(at(input, text, 0).start, text, name);
    assert_parse(
        "declarations_in_conditions",
        Entry::Body,
        input,
        &[
            error("let user = find(1)", "user"),
            error("string line = next()", "line"),
            error("Todo? t = first(l)", "t"),
        ],
    );

    let input = concat!(
        "@if (let user = find(1)) {\n  <p>@{user.name}</p>\n}\n",
        "<i>z</i>\n",
    );
    let text = "let user = find(1)";
    assert_parse(
        "a_declaration_in_a_condition_of_markup",
        Entry::Content,
        input,
        &[no_declaration(at(input, text, 0).start, text, "user")],
    );
}

/// `**` in the value is a mistake of its own, and so is the `let`. The error over the declaration stands
/// for both until that's moved.
#[test]
fn a_mistake_in_the_value_of_a_declaration_in_a_condition_is_found_inside_its_error() {
    let input = "if (let a = f(b ** 2)) { d() }\nz = 1\n";
    let text = "let a = f(b ** 2)";
    let found = [
        diag(
            Code::S156,
            at(input, "let", 0),
            "let",
            "Laros has no `let`",
            "Write a type, like mut … a.",
        ),
        no_declaration(at(input, text, 0).start, text, "a"),
        diag(
            Code::S056,
            at(input, "**", 0),
            "**",
            "`**` is JavaScript's, and Laros has no exponent operator",
            "Write math.pow(b, 2).",
        ),
    ];
    let name = "a_mistake_in_a_declaration_in_a_condition";
    let checked = assert_parse(name, Entry::Body, input, &found[1..2]);
    assert_eq!(checked.found, found);
}

/// None of these declares anything: `let`, `const` and `var` are names like any other.
#[test]
fn a_condition_that_only_holds_names_like_those_is_no_error() {
    let input = concat!(
        "if (let) { a() }\n",
        "while (var < const) { a() }\n",
        "if (let(a)) { b() }\n",
        "if (let.a == var.b) { b() }\n",
        "z = 1\n",
    );
    assert_parse("conditions_of_names", Entry::Body, input, &[]);
}
