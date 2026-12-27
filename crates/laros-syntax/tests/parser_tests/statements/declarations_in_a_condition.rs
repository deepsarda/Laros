//! `if (let user = find())` is the row of Expressions, rule 2, whose advice is "the declaration on
//! the line above, and a test of its variable" (Language specification → Expressions). It's one
//! error, from the declaration to the end of its value, and what the condition decides still reads.

use laros_diagnostics::NoteId;
use laros_diagnostics::messages::{S065, S173, S176};
use laros_diagnostics::words::Place::Between;

use crate::around::{assert_none, differs};
use crate::recovery::behind_the_token_before;
use crate::{Diag, Entry, assert_errors, assert_parse, at, diag, of_word};

/// The error over the declaration `text`, which starts at `start`.
fn no_declaration(start: usize, text: &str) -> Diag {
    diag(S176::Variable {}, start..start + text.len(), text)
}

/// Each declaration, and the name it declares. In the last two, the line ends where the type goes.
const DECLARATIONS: [(&str, &str); 17] = [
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
    ("mut n:\n", "n"),
    ("let n:\n", "n"),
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
                no_declaration(start, text.trim_end())
            }));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn the_errors_of_declarations_in_conditions() {
    let input = concat!(
        "if (let user = find(1)) { greet(user) } else { b() }\n",
        "while (string line = next()) {\n  log(line)\n}\n",
        "x = if (c && Todo? t = first(l)) t.title else \"\"\n",
        "z = 1\n",
    );
    let error = |text: &str| no_declaration(at(input, text, 0).start, text);
    assert_errors(
        Entry::Body,
        input,
        &[
            error("let user = find(1)"),
            error("string line = next()"),
            error("Todo? t = first(l)"),
        ],
    );

    let input = concat!(
        "@if (let user = find(1)) {\n  <p>@{user.name}</p>\n}\n",
        "<i>z</i>\n",
    );
    let text = "let user = find(1)";
    assert_errors(
        Entry::Content,
        input,
        &[no_declaration(at(input, text, 0).start, text)],
    );
}

/// `**` in the value is a mistake of its own. The error over the declaration stands for it until that's
/// moved.
#[test]
fn a_mistake_in_the_value_of_a_declaration_in_a_condition_is_found_inside_its_error() {
    let input = "if (let a = f(b ** 2)) { d() }\nz = 1\n";
    let text = "let a = f(b ** 2)";
    let found = [
        no_declaration(at(input, text, 0).start, text),
        of_word("**", Between, at(input, "**", 0)),
    ];
    let name = "a_mistake_in_a_declaration_in_a_condition";
    let checked = assert_parse(name, Entry::Body, input, &found[..1]);
    assert_eq!(checked.found, found);
}

/// The missing value is the one mistake then.
#[test]
fn a_declaration_in_a_condition_with_nothing_behind_its_equals_sign_only_lacks_its_value() {
    let input = "if (let n = ) { g() }\nz = 1\n";
    let message = S065::Value {
        sign: "=",
        what: NoteId::MissingValue,
    };
    let error = diag(message, behind_the_token_before(input, ")", 0), "");
    assert_errors(Entry::Body, input, &[error]);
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

/// Rust's, whose block stands behind the value. What the pattern names is declared.
#[test]
fn the_trees_of_if_let_and_while_let() {
    let input = concat!(
        "if let Some(user) = find(1) {\n",
        "  greet(user)\n",
        "} else {\n",
        "  b()\n",
        "}\n",
        "while let line = next() {\n",
        "  log(line)\n",
        "}\n",
        "z = 1\n",
    );
    assert_parse(
        "if_let_and_while_let",
        Entry::Body,
        input,
        &[
            diag(S176::IfLet {}, at(input, "if let", 0), "if let"),
            diag(S176::WhileLet {}, at(input, "while let", 0), "while let"),
        ],
    );
}

/// No type ends in `??`, so what stands before it is a value, and the `=` was meant to compare.
#[test]
fn an_equals_sign_behind_two_question_marks_in_a_condition_is_no_declaration() {
    let input = "if (a ?? b = c) { d() }\nz = 1\n";
    let expected = diag(S173::Test {}, at(input, "=", 0), "=").not_safe("==");
    assert_errors(Entry::Body, input, &[expected]);
}
