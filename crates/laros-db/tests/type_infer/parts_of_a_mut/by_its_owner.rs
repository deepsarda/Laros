//! What the owner of a `mut` changes: a field, an item, a map's entry, with a value that fits.

use laros_diagnostics::messages::{T014, T016, T024};

use crate::programs::Says;

use super::{In, assert_errors, assert_types, mismatch};

#[test]
fn a_function_changes_every_part_of_its_own_mut() {
    use In::Function;
    assert_types(&[
        (
            Function,
            "mut Profile p = who\np.name = \"Asha\"",
            &[
                "who: Profile",
                "p: Profile",
                "p.name: string",
                "\"Asha\": string",
            ],
        ),
        (
            Function,
            "mut Profile p = who\np.age += 1",
            &["who: Profile", "p: Profile", "p.age: number", "1: number"],
        ),
        (
            Function,
            "mut Profile p = who\nif (p.home != null) { p.home.city = \"Surat\" }",
            &[
                "who: Profile",
                "p: Profile",
                "p.home: Address?",
                "null: Address?",
                "p.home != null: boolean",
                "p: Profile",
                "p.home: Address",
                "p.home.city: string",
                "\"Surat\": string",
            ],
        ),
        (
            Function,
            "mut List<Todo> todos = all\ntodos[0].done = true",
            &[
                "all: List<Todo>",
                "todos: List<Todo>",
                "0: number",
                "todos[0]: Todo",
                "todos[0].done: boolean",
                "true: boolean",
            ],
        ),
        (
            Function,
            "mut List<number> scores = [1]\nscores[0] = scores[1] ?? 0",
            &[
                "1: number",
                "[1]: List<number>",
                "scores: List<number>",
                "0: number",
                "scores[0]: number",
                "scores: List<number>",
                "1: number",
                "scores[1]: number?",
                "0: number",
                "scores[1] ?? 0: number",
            ],
        ),
        (
            Function,
            "mut List<number> scores = [1]\nscores[0] += 1",
            &[
                "1: number",
                "[1]: List<number>",
                "scores: List<number>",
                "0: number",
                "scores[0]: number",
                "1: number",
            ],
        ),
        (
            Function,
            "mut List<List<number>> grid = [[1]]\ngrid[0][0] = 5",
            &[
                "1: number",
                "[1]: List<number>",
                "[[1]]: List<List<number>>",
                "grid: List<List<number>>",
                "0: number",
                "grid[0]: List<number>",
                "0: number",
                "grid[0][0]: number",
                "5: number",
            ],
        ),
        (
            Function,
            "mut Map<string, number> counts = ages\ncounts[key] = 21",
            &[
                "ages: Map<string, number>",
                "counts: Map<string, number>",
                "key: string",
                "counts[key]: number",
                "21: number",
            ],
        ),
        (
            Function,
            "mut Map<string, number> counts = ages\ncounts[key] = (counts[key] ?? 0) + 1",
            &[
                "ages: Map<string, number>",
                "counts: Map<string, number>",
                "key: string",
                "counts[key]: number",
                "counts: Map<string, number>",
                "key: string",
                "counts[key]: number?",
                "0: number",
                "counts[key] ?? 0: number",
                "1: number",
                "(counts[key] ?? 0) + 1: number",
            ],
        ),
        (
            Function,
            "mut Profile p = who\np.scores[key] = 21",
            &[
                "who: Profile",
                "p: Profile",
                "p.scores: Map<string, number>",
                "key: string",
                "p.scores[key]: number",
                "21: number",
            ],
        ),
    ]);
}

#[test]
fn a_method_updates_every_part_of_its_own_mut() {
    use In::Function;
    assert_types(&[
        (
            Function,
            "mut List<string> tags = who.tags\ntags.append(\"web\")",
            &[
                "who: Profile",
                "who.tags: List<string>",
                "tags: List<string>",
                "\"web\": string",
                "tags.append(\"web\"): void",
            ],
        ),
        (
            Function,
            "mut Profile p = who\np.tags.append(\"web\")",
            &[
                "who: Profile",
                "p: Profile",
                "p.tags: List<string>",
                "\"web\": string",
                "p.tags.append(\"web\"): void",
            ],
        ),
        (
            Function,
            "mut Profile p = who\np.scores.set(key, 21)",
            &[
                "who: Profile",
                "p: Profile",
                "p.scores: Map<string, number>",
                "key: string",
                "21: number",
                "p.scores.set(key, 21): void",
            ],
        ),
        (
            Function,
            "mut List<Todo> todos = all\ntodos[0].tags.append(\"web\")",
            &[
                "all: List<Todo>",
                "todos: List<Todo>",
                "0: number",
                "todos[0]: Todo",
                "todos[0].tags: List<string>",
                "\"web\": string",
                "todos[0].tags.append(\"web\"): void",
            ],
        ),
    ]);
}

#[test]
fn whoever_owns_a_mut_changes_its_parts_from_every_block_that_may() {
    use In::{Component, Function, Store};
    assert_types(&[
        // The blocks of a function run in place.
        (
            Function,
            "mut Profile p = who\nfor (Todo todo of all) {\n  if (todo.done) { p.age += 1 }\n}",
            &[
                "who: Profile",
                "all: List<Todo>",
                "todo: Todo",
                "todo.done: boolean",
                "p: Profile",
                "p.age: number",
                "1: number",
            ],
        ),
        // A lambda has variables of its own.
        (
            Function,
            "all.forEach((Todo todo) => {\n  mut Todo own = todo\n  own.done = true\n})",
            &[
                "all: List<Todo>",
                "todo: Todo",
                "own: Todo",
                "own.done: boolean",
                "true: boolean",
                "(Todo todo) => { mut Todo own = todo own.done = true }: (Todo) => void",
                "all.forEach((Todo todo) => { mut Todo own = todo own.done = true }): void",
            ],
        ),
        // A component's state, from a handler, a function's lambda and a timer.
        (
            Component,
            "mut Todo draft = todo\n<button on:click=@{() => draft.done = !draft.done}>Done</button>",
            &[
                "todo: Todo",
                "draft: Todo",
                "draft.done: boolean",
                "draft: Todo",
                "draft.done: boolean",
                "!draft.done: boolean",
                "() => draft.done = !draft.done: () => void",
            ],
        ),
        (
            Component,
            "mut Todo draft = todo\nfunction void copy() { names.forEach((string name) => draft.tags.append(name)) }",
            &[
                "todo: Todo",
                "names: List<string>",
                "draft: Todo",
                "draft.tags: List<string>",
                "name: string",
                "draft.tags.append(name): void",
                "(string name) => draft.tags.append(name): (string) => void",
                "names.forEach((string name) => draft.tags.append(name)): void",
            ],
        ),
        (
            Component,
            "mut Todo draft = todo\nafter(3s) { draft.done = true }",
            &[
                "todo: Todo",
                "3s: Duration",
                "draft: Todo",
                "draft.done: boolean",
                "true: boolean",
                "after(3s) { draft.done = true }: Timer",
            ],
        ),
        (
            Store,
            "mut string mode = \"light\"\nfunction void toggle() { mode = if (mode == \"light\") \"dark\" else \"light\" }",
            &[
                "\"light\": string",
                "mode: string",
                "mode: string",
                "\"light\": string",
                "mode == \"light\": boolean",
                "\"dark\": string",
                "\"light\": string",
                "if (mode == \"light\") \"dark\" else \"light\": string",
            ],
        ),
        (
            Store,
            "mut List<Todo> items = []\nfunction void finish(number i) { items[i].done = true }",
            &[
                "[]: List<Todo>",
                "items: List<Todo>",
                "i: number",
                "items[i]: Todo",
                "items[i].done: boolean",
                "true: boolean",
            ],
        ),
        (
            Store,
            "mut Map<string, number> counts = {}\nfunction void count(string word) { counts[word] = (counts[word] ?? 0) + 1 }",
            &[
                "{}: Map<string, number>",
                "counts: Map<string, number>",
                "word: string",
                "counts[word]: number",
                "counts: Map<string, number>",
                "word: string",
                "counts[word]: number?",
                "0: number",
                "counts[word] ?? 0: number",
                "1: number",
                "(counts[word] ?? 0) + 1: number",
            ],
        ),
    ]);
}

#[test]
fn a_part_of_a_mut_takes_only_a_value_of_its_type() {
    use In::Function;
    assert_errors(vec![
        (
            Function,
            "mut Profile p = who\np.age = «\"21\"»",
            mismatch("string", "number"),
        ),
        (
            Function,
            "mut List<Todo> todos = all\ntodos[0].done = «1»",
            mismatch("number", "boolean"),
        ),
        (
            Function,
            "mut List<number> scores = [1]\nscores[0] = «scores[1]»",
            mismatch("number?", "number"),
        ),
        (
            Function,
            "mut Map<string, number> counts = ages\ncounts[key] = «key»",
            mismatch("string", "number"),
        ),
        (
            Function,
            "mut Map<string, number> counts = ages\ncounts[«1»] = 21",
            mismatch("number", "string"),
        ),
        (
            Function,
            "mut List<Todo> todos = all\ntodos[«key»].done = true",
            T024::IndexNotNumber { found: "string" }.into(),
        ),
        (
            Function,
            "mut Profile p = who\n«p.nmae» = \"Asha\"",
            T014::Near {
                ty: "Profile",
                name: "nmae",
                near: "name",
            }
            .into(),
        ),
        (
            Function,
            "mut List<string> tags = who.tags\n«tags.length» = 0",
            T016::NotAField { name: "length" }.into(),
        ),
        (
            Function,
            "mut Profile p = who\np.tags.append(«1»)",
            mismatch("number", "string"),
        ),
    ]);
}

/// "An entry that isn't there yet is nothing unusual in a map, so `ages[name] += 1` and `users[id].name = "Asha"` don't
/// compile. Say what to start with" (Assignment, rule 6). An updating method is an assignment too (rule 3).
#[test]
fn an_entry_of_a_map_is_only_changed_as_a_whole() {
    use In::{Function, Store};
    let nothing_there = |entry, sign, start, value| -> Says {
        T024::NothingToStartWith {
            entry,
            sign,
            start,
            value,
        }
        .into()
    };
    let part_of_a_record = |entry| -> Says { T024::PartOfARecord { entry }.into() };
    let part_of_a_list = |entry| -> Says { T024::PartOfAList { entry }.into() };
    let part_of_a_map = |entry| -> Says { T024::PartOfAMap { entry }.into() };
    assert_errors(vec![
        (
            Function,
            "mut Map<string, number> counts = ages\n«counts[key]» += 1",
            nothing_there("counts[key]", "+", "0", "1"),
        ),
        (
            Function,
            "mut Profile p = who\n«p.scores[key]» -= who.age",
            nothing_there("p.scores[key]", "-", "0", "who.age"),
        ),
        // Nobody can say what a product starts with.
        (
            Function,
            "mut Map<string, number> counts = ages\n«counts[key]» *= 2",
            nothing_there("counts[key]", "*", "…", "2"),
        ),
        (
            Store,
            "mut Map<string, number> counts = {}\nfunction void count(string word) { «counts[word]» += 1 }",
            nothing_there("counts[word]", "+", "0", "1"),
        ),
        (
            Function,
            "mut Map<string, Profile> users = { \"a\": who }\n«users[key]».name = \"Asha\"",
            part_of_a_record("users[key]"),
        ),
        (
            Function,
            "mut Map<string, Profile> users = { \"a\": who }\n«users[key]».age += 1",
            part_of_a_record("users[key]"),
        ),
        // The entry is a record, whatever changes inside of it.
        (
            Function,
            "mut Map<string, Profile> users = { \"a\": who }\n«users[key]».tags.append(\"web\")",
            part_of_a_record("users[key]"),
        ),
        (
            Function,
            "mut Map<string, List<Todo>> groups = {}\nfor (Todo todo of all) { «groups[todo.title]».append(todo) }",
            part_of_a_list("groups[todo.title]"),
        ),
        (
            Function,
            "mut Map<string, List<string>> tags = { \"a\": who.tags }\n«tags[key]»[0] = \"web\"",
            part_of_a_list("tags[key]"),
        ),
        (
            Function,
            "mut Map<string, Map<string, number>> grid = { \"a\": ages }\n«grid[key]»[key] = 1",
            part_of_a_map("grid[key]"),
        ),
        // Here the map itself may be missing.
        (
            Function,
            "mut Map<string, number>? counts = null\n«counts[key]» = 1",
            T024::MaybeNull {
                found: "Map<string, number>?",
            }
            .into(),
        ),
    ]);
}

/// What the errors above say to write.
#[test]
fn an_entry_of_a_map_is_set_from_what_is_there_or_from_a_start() {
    use In::Function;
    assert_types(&[
        (
            Function,
            "mut Map<string, Profile> users = {}\nProfile? user = users[key]\nif (user != null) { users[key] = user.with(name: \"Asha\") }",
            &[
                "{}: Map<string, Profile>",
                "users: Map<string, Profile>",
                "key: string",
                "users[key]: Profile?",
                "user: Profile?",
                "null: Profile?",
                "user != null: boolean",
                "users: Map<string, Profile>",
                "key: string",
                "users[key]: Profile",
                "user: Profile",
                "\"Asha\": string",
                "user.with(name: \"Asha\"): Profile",
            ],
        ),
        (
            Function,
            "mut Map<string, List<Todo>> groups = {}\nfor (Todo todo of all) { groups[todo.title] = (groups[todo.title] ?? []).appended(todo) }",
            &[
                "{}: Map<string, List<Todo>>",
                "all: List<Todo>",
                "groups: Map<string, List<Todo>>",
                "todo: Todo",
                "todo.title: string",
                "groups[todo.title]: List<Todo>",
                "groups: Map<string, List<Todo>>",
                "todo: Todo",
                "todo.title: string",
                "groups[todo.title]: List<Todo>?",
                "[]: List<Todo>",
                "groups[todo.title] ?? []: List<Todo>",
                "todo: Todo",
                "(groups[todo.title] ?? []).appended(todo): List<Todo>",
            ],
        ),
        (
            Function,
            "mut Map<string, Map<string, number>> grid = {}\ngrid[key] = (grid[key] ?? {}).with(key, 1)",
            &[
                "{}: Map<string, Map<string, number>>",
                "grid: Map<string, Map<string, number>>",
                "key: string",
                "grid[key]: Map<string, number>",
                "grid: Map<string, Map<string, number>>",
                "key: string",
                "grid[key]: Map<string, number>?",
                "{}: Map<string, number>",
                "grid[key] ?? {}: Map<string, number>",
                "key: string",
                "1: number",
                "(grid[key] ?? {}).with(key, 1): Map<string, number>",
            ],
        ),
    ]);
}
