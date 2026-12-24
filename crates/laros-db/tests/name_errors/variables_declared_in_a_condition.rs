//! A condition that declares its variable, like `if (let user = find())`, is one error, and the
//! variable is still known in what the condition decides, its `else` included, and below it: "One
//! mistake gives one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors).
//! A name that nothing declares is reported there as ever.

use laros_diagnostics::Code;

use crate::{Expected, assert_declares, assert_errors, error, unknown};

const PATH: &str = "components/c.component.lr";

fn declared_in_a_condition(name: &str) -> Expected {
    error(
        Code::S176,
        "a condition can't declare a variable",
        &format!("Declare `{name}` on the line above, and test it here."),
    )
}

/// A file whose function and component hold `code` and `markup`.
fn file_with(code: &str, markup: &str) -> String {
    [
        "record Task { string title }\n",
        "function Task? find() { return null }\n",
        "function void show(Task task) { }\n",
        &format!("function void f(boolean ready) {{\n  {code}\n}}\n"),
        &format!("component C(boolean ready) {{\n  <div>{markup}</div>\n}}\n"),
    ]
    .concat()
}

/// Each declaration of `task`.
const DECLARATIONS: [&str; 6] = [
    "«let task = find()»",
    "«const task = find()»",
    "«Task? task = find()»",
    "«mut Task? task = find()»",
    "«let task: Task = find()»",
    "«task := find()»",
];

/// Conditions with `§` for the declaration, and `¤` where its variable is read.
#[test]
fn a_variable_declared_in_a_condition_is_known_in_what_the_condition_decides() {
    let in_code = [
        "if (§) { show(¤) }",
        "while (§) {\n    show(¤)\n  }",
        "if (ready) { } else if (§) { show(¤) }",
        "string s = if (§) ¤.title else \"\"",
        "string s = if (§) { ¤.title } else { \"\" }",
        "if (§) { show(¤) } else { show(¤) }",
        // The advice declares it on the line above, where it's known to the block's end.
        "if (§) { }\n  show(¤)",
    ];
    let in_markup = [
        "@if (§) { <p>@{¤.title}</p> }",
        "@if (ready) { <p>a</p> } else if (§) { <p>@{¤.title}</p> }",
        "@if (§) { <p>a</p> } else { <p>@{¤.title}</p> }",
    ];
    let in_code = in_code.map(|code| file_with(code, ""));
    let in_markup = in_markup.map(|markup| file_with("", markup));
    for file in in_code.iter().chain(&in_markup) {
        for declaration in DECLARATIONS {
            assert_declares(
                (PATH, file),
                (declaration, "ready"),
                "«task»",
                &[declared_in_a_condition("task")],
            );
        }
    }
}

#[test]
fn a_name_declared_nowhere_is_still_an_error_below_such_a_condition() {
    let code = "if («let task = find()») { show(task, «nope») }";
    assert_errors(
        &[(PATH, &file_with(code, ""))],
        &[declared_in_a_condition("task"), unknown("nope", None)],
    );
}

/// The advice, followed.
#[test]
fn a_declaration_on_the_line_above_and_its_test_have_no_error() {
    let code = "Task? task = find()\n  if (task != null) { show(task) }";
    assert_errors(&[(PATH, &file_with(code, ""))], &[]);
}
