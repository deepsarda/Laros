//! What a test for `null` still says once a list has been changed. `todos.removeAt(0)` "means `todos =
//! todos.removedAt(0)`" (Language specification → Statements → Assignment, rule 3), so a test of `todos.first` says nothing
//! about the first item that's there now. The list itself is still there.

use laros_diagnostics::messages::{T014, T016};

use crate::programs::Says;

use super::{In, assert_errors, assert_types};

fn may_be_null() -> Says {
    T014::NullableReceiver {
        inner: "Todo",
        name: "title",
    }
    .into()
}

#[test]
fn an_updating_call_ends_what_a_test_said_about_the_parts_of_its_list() {
    use In::Function;
    let changes = [
        "todos.removeAt(0)",
        "todos.removeWhere((Todo t) => t.done)",
        "todos.reverse()",
        // The same as the first, written as an assignment.
        "todos = todos.removedAt(0)",
    ];
    let rows = changes.map(|change| {
        format!(
            "mut List<Todo> todos = all\nif (todos.first != null) {{\n  {change}\n  string title = «todos.first.title»\n}}"
        )
    });
    let rows = rows
        .iter()
        .map(|row| (Function, row.as_str(), may_be_null()));
    assert_errors(rows.collect());
    assert_errors(vec![
        // A list in a field.
        (
            Function,
            "mut Profile p = who\nif (p.tags.first != null) {\n  p.tags.append(\"web\")\n  number count = «p.tags.first.length»\n}",
            T014::NullableReceiver {
                inner: "string",
                name: "length",
            }
            .into(),
        ),
        // In a branch that goes on.
        (
            Function,
            "mut List<Todo> todos = all\nif (todos.first != null) {\n  if (key == \"a\") { todos.removeAt(0) }\n  string title = «todos.first.title»\n}",
            may_be_null(),
        ),
        // In a loop, below the line that reads it.
        (
            Function,
            "mut List<Todo> todos = all\nif (todos.first != null) {\n  for (string word of words) {\n    string title = «todos.first.title»\n    todos.removeAt(0)\n  }\n}",
            T016::NarrowingEndedByLoop {
                name: "todos.first",
            }
            .into(),
        ),
    ]);
}

#[test]
fn an_updating_call_leaves_what_a_test_said_about_everything_else() {
    use In::Function;
    assert_types(&[
        // The list itself can't be `null` because of it.
        (
            Function,
            "mut List<string>? tags = maybe?.tags\nif (tags != null) {\n  tags.append(\"web\")\n  number count = tags.length\n}",
            &[
                "maybe: Profile?",
                "maybe?.tags: List<string>?",
                "tags: List<string>?",
                "null: List<string>?",
                "tags != null: boolean",
                "tags: List<string>",
                "\"web\": string",
                "tags.append(\"web\"): void",
                "tags: List<string>",
                "tags.length: number",
            ],
        ),
        (
            Function,
            "mut List<string>? tags = maybe?.tags\nif (tags != null) {\n  for (string word of words) { tags.append(word) }\n  number count = tags.length\n}",
            &[
                "maybe: Profile?",
                "maybe?.tags: List<string>?",
                "tags: List<string>?",
                "null: List<string>?",
                "tags != null: boolean",
                "words: List<string>",
                "tags: List<string>",
                "word: string",
                "tags.append(word): void",
                "tags: List<string>",
                "tags.length: number",
            ],
        ),
        // Nor can what's around it, or beside it.
        (
            Function,
            "mut Profile? user = maybe\nif (user != null && user.home != null) {\n  user.tags.append(\"web\")\n  string city = user.home.city\n}",
            &[
                "maybe: Profile?",
                "user: Profile?",
                "null: Profile?",
                "user != null: boolean",
                "user: Profile",
                "user.home: Address?",
                "null: Address?",
                "user.home != null: boolean",
                "user != null && user.home != null: boolean",
                "user: Profile",
                "user.tags: List<string>",
                "\"web\": string",
                "user.tags.append(\"web\"): void",
                "user: Profile",
                "user.home: Address",
                "user.home.city: string",
            ],
        ),
        // A copy changes nothing.
        (
            Function,
            "mut List<Todo> todos = all\nif (todos.first != null) {\n  List<Todo> rest = todos.removedAt(0)\n  string title = todos.first.title\n}",
            &[
                "all: List<Todo>",
                "todos: List<Todo>",
                "todos.first: Todo?",
                "null: Todo?",
                "todos.first != null: boolean",
                "todos: List<Todo>",
                "0: number",
                "todos.removedAt(0): List<Todo>",
                "todos: List<Todo>",
                "todos.first: Todo",
                "todos.first.title: string",
            ],
        ),
        // The branch with the call never comes back.
        (
            Function,
            "mut List<Todo> todos = all\nif (todos.first != null) {\n  if (key == \"a\") {\n    todos.removeAt(0)\n    return\n  }\n  string title = todos.first.title\n}",
            &[
                "all: List<Todo>",
                "todos: List<Todo>",
                "todos.first: Todo?",
                "null: Todo?",
                "todos.first != null: boolean",
                "key: string",
                "\"a\": string",
                "key == \"a\": boolean",
                "todos: List<Todo>",
                "0: number",
                "todos.removeAt(0): void",
                "todos: List<Todo>",
                "todos.first: Todo",
                "todos.first.title: string",
            ],
        ),
    ]);
}
