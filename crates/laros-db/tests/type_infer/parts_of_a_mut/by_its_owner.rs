//! What the owner of a `mut` changes: a field, an item, a map's entry, with a value that fits.

use laros_diagnostics::messages::{T014, T016, T024};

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
        // The list has a first item, or it panics, and the map in there gets an entry.
        (
            Function,
            "mut List<Map<string, number>> rows = [ages]\nrows[0][key] = 1",
            &[
                "ages: Map<string, number>",
                "[ages]: List<Map<string, number>>",
                "rows: List<Map<string, number>>",
                "0: number",
                "rows[0]: Map<string, number>",
                "key: string",
                "rows[0][key]: number",
                "1: number",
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
