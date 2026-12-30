//! What nobody changes: a part of a constant, a parameter, a prop, a store, or another function's `mut`.

use laros_diagnostics::messages::T016;

use crate::programs::Says;
use crate::rows_in_a_project::assert_files;

use super::{In, assert_errors, needs_mut, not_mutable, owned_outside};

#[test]
fn what_is_not_mut_keeps_its_parts() {
    use In::{Component, Function, Page};
    assert_errors(vec![
        // A constant.
        (
            Function,
            "Profile p = who\n«p.name» = \"Asha\"",
            not_mutable("p"),
        ),
        (
            Function,
            "List<Todo> todos = all\n«todos[0].done» = true",
            not_mutable("todos"),
        ),
        (
            Function,
            "Map<string, number> counts = ages\n«counts[key]» = 21",
            not_mutable("counts"),
        ),
        (
            Function,
            "Profile p = who\n«p.tags.append(\"web\")»",
            needs_mut("append", "appended"),
        ),
        (
            Function,
            "Profile p = who\n«p.scores.set(key, 21)»",
            needs_mut("set", "with"),
        ),
        // A constant of the file.
        (
            Function,
            "«words[0]» = \"b\"",
            T016::AtTheTopOfAFile { name: "words" }.into(),
        ),
        (
            Function,
            "«words».append(\"b\")",
            T016::AtTheTopOfAFile { name: "words" }.into(),
        ),
        // A parameter.
        (Function, "«who.name» = \"Asha\"", not_mutable("who")),
        (Function, "«all[0].done» = true", not_mutable("all")),
        (Function, "«ages[key]» = 21", not_mutable("ages")),
        (
            Function,
            "«all.removeAt(0)»",
            needs_mut("removeAt", "removedAt"),
        ),
        (
            Function,
            "«who.tags.append(\"web\")»",
            needs_mut("append", "appended"),
        ),
        (
            Page,
            "function void next() { «id» += 1 }",
            not_mutable("id"),
        ),
        // A loop's variable, though the list is `mut`.
        (
            Function,
            "mut List<Todo> todos = all\nfor (Todo todo of todos) { «todo.done» = true }",
            not_mutable("todo"),
        ),
        (
            Function,
            "mut List<Todo> todos = all\nfor (Todo todo of todos) { «todo.tags.append(\"web\")» }",
            needs_mut("append", "appended"),
        ),
        // A `derived`, though what it's worked out from is state.
        (
            Component,
            "mut List<string> own = names\nderived List<string> shown = own\nfunction void clear() { «shown[0]» = \"\" }",
            not_mutable("shown"),
        ),
        (
            Component,
            "mut List<string> own = names\nderived List<string> shown = own\nfunction void add() { «shown.append(\"a\")» }",
            needs_mut("append", "appended"),
        ),
    ]);
}

#[test]
fn a_component_changes_no_part_of_a_prop() {
    use In::Component;
    let prop = |name| -> Says {
        let component = "TodoItem";
        T016::Prop { name, component }.into()
    };
    assert_errors(vec![
        (
            Component,
            "<button on:click=@{() => «todo.done» = true}>Done</button>",
            prop("todo"),
        ),
        (
            Component,
            "function void finish() { «todo.done» = true }",
            prop("todo"),
        ),
        (
            Component,
            "function void reset() { «names» = [] }",
            prop("names"),
        ),
        (
            Component,
            "function void add() { «names».append(\"a\") }",
            prop("names"),
        ),
        (
            Component,
            "function void add() { «todo.tags».append(\"a\") }",
            prop("todo"),
        ),
    ]);
}

#[test]
fn only_a_store_changes_its_state() {
    use In::UsesStore;
    let store = || -> Says { T016::Store { name: "Theme" }.into() };
    assert_errors(vec![
        (
            UsesStore,
            "<button on:click=@{() => «Theme.mode» = \"dark\"}>Dark</button>",
            store(),
        ),
        (
            UsesStore,
            "function void clear() { «Theme.recent[0]» = \"\" }",
            store(),
        ),
    ]);
}

#[test]
fn a_function_inside_a_function_changes_no_part_of_the_outer_mut() {
    use In::{Component, Function};
    assert_errors(vec![
        (
            Function,
            "mut number done = 0\nall.forEach((Todo todo) => «done» += 1)",
            owned_outside("done", "change", "this lambda"),
        ),
        (
            Function,
            "mut Profile p = who\nall.forEach((Todo todo) => «p.age» += 1)",
            owned_outside("p", "change", "this lambda"),
        ),
        (
            Function,
            "mut Profile p = who\nall.forEach((Todo todo) => «p.tags».append(todo.title))",
            owned_outside("p", "change", "this lambda"),
        ),
        (
            Function,
            "mut Profile p = who\nfunction void grow() { «p.age» += 1 }\ngrow()",
            owned_outside("p", "change", "this function"),
        ),
        (
            Function,
            "mut Profile p = who\nafter response { «p.age» = 1 }",
            owned_outside("p", "change", "this block"),
        ),
        (
            Function,
            "all.forEach((Todo todo) => {\n  mut Todo own = todo\n  todo.tags.forEach((string tag) => «own.title» = tag)\n})",
            owned_outside("own", "the lambda around it", "this lambda"),
        ),
        // A component owns its state, and not what a function of it declares.
        (
            Component,
            "function void count() {\n  mut Todo copy = todo\n  Timer later = after(3s) { «copy.done» = true }\n}",
            owned_outside("copy", "count", "this block"),
        ),
    ]);
}

/// "A variable at the top of a file can't be `mut`." Each of the ways out that the help names is right.
#[test]
fn what_is_at_the_top_of_a_file_never_changes() {
    let at_the_top = || vec![T016::AtTheTopOfAFile { name: "count" }.into()];
    let store = "store Cart {\n  mut number count = 0\n  function void add() { count += 1 }\n}\n";
    let database = "tag Visits\n\n@writes(Visits)\nfunction void add() { todo() }\n";
    assert_files(
        &[("lib/cart.store.lr", store), ("db/visits.lr", database)],
        vec![
            (
                "lib/a.lr",
                "number count = 1\nfunction void next() { «count» = 2 }\n",
                at_the_top(),
            ),
            (
                "ui/a.component.lr",
                "number count = 0\ncomponent A() { <button on:click=@{() => «count» += 1}>@{count}</button> }\n",
                at_the_top(),
            ),
            (
                "lib/a.lr",
                "number count = 1\nfunction number next() {\n  mut number left = count\n  left += 1\n  return left\n}\n",
                vec![],
            ),
            (
                "ui/a.component.lr",
                "component A() {\n  mut number count = 0\n  <button on:click=@{() => count += 1}>@{count}</button>\n}\n",
                vec![],
            ),
            (
                "ui/a.component.lr",
                "import { Cart } from \"~/lib/cart.store\"\ncomponent A() uses Cart { <button on:click=@{() => Cart.add()}>@{Cart.count}</button> }\n",
                vec![],
            ),
            (
                "lib/a.server.lr",
                "@public\nexpose function void next() { db.visits.add()? }\n",
                vec![],
            ),
        ],
    );
}
