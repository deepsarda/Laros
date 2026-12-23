//! A condition that declares its variable, like `if (let user = find())`, is one error, and the
//! variable is still known in what the condition decides, its `else` included, and below it: "One
//! mistake gives one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors).
//! A name that nothing declares is reported there as ever.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, unknown};

fn declared_in_a_condition(name: &str) -> Expected {
    error(
        Code::S176,
        "a condition can't declare a variable",
        &format!("Declare `{name}` on the line above, and test it here."),
    )
}

/// Asserts the errors of a file whose function and component hold `code` and `markup`.
#[track_caller]
fn assert_in_a_file(code: &str, markup: &str, expected: &[Expected]) {
    let source = [
        "record Todo { string title }\n",
        "function Todo? find() { return null }\n",
        "function void show(Todo todo) { }\n",
        &format!("function void f(boolean ready) {{\n  {code}\n}}\n"),
        &format!("component C(boolean ready) {{\n  <div>{markup}</div>\n}}\n"),
    ]
    .concat();
    assert_errors(&[("components/c.component.lr", &source)], expected);
}

/// Each declaration of `todo`.
const DECLARATIONS: [&str; 6] = [
    "let todo = find()",
    "const todo = find()",
    "Todo? todo = find()",
    "mut Todo? todo = find()",
    "let todo: Todo = find()",
    "todo := find()",
];

#[test]
fn a_variable_declared_in_a_condition_is_known_in_what_the_condition_decides() {
    for declaration in DECLARATIONS {
        for code in [
            "if (§) { show(todo) }",
            "while (§) {\n    show(todo)\n  }",
            "if (ready) { } else if (§) { show(todo) }",
            "string s = if (§) todo.title else \"\"",
            "string s = if (§) { todo.title } else { \"\" }",
            "if (§) { show(todo) } else { show(todo) }",
            // The advice declares it on the line above, where it's known to the block's end.
            "if (§) { }\n  show(todo)",
        ] {
            let code = code.replace('§', &format!("«{declaration}»"));
            assert_in_a_file(&code, "", &[declared_in_a_condition("todo")]);
        }
        for markup in [
            "@if (§) { <p>@{todo.title}</p> }",
            "@if (ready) { <p>a</p> } else if (§) { <p>@{todo.title}</p> }",
            "@if (§) { <p>a</p> } else { <p>@{todo.title}</p> }",
        ] {
            let markup = markup.replace('§', &format!("«{declaration}»"));
            assert_in_a_file("", &markup, &[declared_in_a_condition("todo")]);
        }
    }
}

#[test]
fn a_name_declared_nowhere_is_still_an_error_below_such_a_condition() {
    assert_in_a_file(
        "if («let todo = find()») { show(todo, «nope») }",
        "",
        &[declared_in_a_condition("todo"), unknown("nope", None)],
    );
}

/// The advice, followed.
#[test]
fn a_declaration_on_the_line_above_and_its_test_have_no_error() {
    assert_in_a_file(
        "Todo? todo = find()\n  if (todo != null) { show(todo) }",
        "",
        &[],
    );
}
