//! What an edit of a method, or beside one, checks again. A method is a declaration of its own, and `self` in it has the
//! type of its `impl` (Compiler → 9. Incremental builds and the 50 ms target → Every kind of edit, and where it stops).

use laros_diagnostics::messages::T010;

use crate::after_an_edit::{CHECKED, Edit, Files, NEW, assert_edits};

const TODOS: &str = "lib/todos.lr";
const USERS: &str = "lib/users.lr";

const PROJECT: &Files = &[
    (
        TODOS,
        "\
record Todo { string title; boolean done }

impl Todo {
  function string shown() { return self.title }
  function boolean isOpen() { return !self.done }
}

function number zero() { return 0 }
",
    ),
    (
        USERS,
        "\
import { Todo } from \"./todos\"

function List<string> allShown(List<Todo> todos) { return todos.map((Todo todo) => todo.shown()) }
function boolean isDone(Todo todo) { return todo.done }
",
    ),
];

#[test]
fn an_edit_in_a_method_checks_that_method_alone() {
    assert_edits(
        PROJECT,
        &[
            Edit {
                path: TODOS,
                from: "{ return self.title }",
                to: "{ return \"@{self.title}!\" }",
                runs: vec![("shown", CHECKED)],
                equal: &[],
                says: vec![],
            },
            Edit {
                path: TODOS,
                from: "  function boolean isOpen",
                to: "\n  <!-- What's left to do. -->\n  function boolean isOpen",
                runs: vec![],
                equal: &[],
                says: vec![],
            },
        ],
    );
}

#[test]
fn another_return_type_of_a_method_checks_what_calls_it_again() {
    let found = "string?";
    assert_edits(
        PROJECT,
        &[Edit {
            path: TODOS,
            from: "function string shown",
            to: "function string? shown",
            runs: vec![
                ("shown", &["signature", "decl_checks", "infer"]),
                ("allShown", CHECKED),
            ],
            equal: &["shown"],
            says: vec![(USERS, "«todo.shown()»", T010::MaybeNull { found }.into())],
        }],
    );
}

/// A call looks its method up among all of the type, so it's checked again. The other methods aren't: none calls it.
#[test]
fn another_method_checks_what_calls_a_method_of_its_type_again() {
    assert_edits(
        PROJECT,
        &[Edit {
            path: TODOS,
            from: "  function boolean isOpen",
            to: "  function boolean hasTitle() { return self.title != \"\" }\n  function boolean isOpen",
            runs: vec![
                ("hasTitle", NEW),
                ("impl Todo", &["signature", "decl_checks"]),
                ("type:Todo", &["impls_of"]),
                // A method can't have a field's name.
                ("Todo", &["decl_checks"]),
                ("allShown", &["infer"]),
            ],
            equal: &["allShown"],
            says: vec![],
        }],
    );
}

#[test]
fn another_declaration_beside_an_impl_checks_none_of_its_methods_again() {
    let beside = |from, to, name| Edit {
        path: TODOS,
        from,
        to,
        runs: vec![(name, NEW), ("type:Todo", &["impls_of"])],
        equal: &[],
        says: vec![],
    };
    assert_edits(
        PROJECT,
        &[
            beside(
                "\nfunction number zero",
                "\nfunction number one() { return 1 }\nfunction number zero",
                "one",
            ),
            beside("number zero()", "number nought()", "nought"),
        ],
    );
}
