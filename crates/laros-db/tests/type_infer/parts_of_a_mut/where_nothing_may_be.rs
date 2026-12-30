//! What an assignment says where there may be nothing to change: an entry that a map may not have, and a map or a list
//! that may be `null` itself. Reading gives `null` there (Language specification → Expressions → Member access and
//! indexing, rule 3).

use laros_diagnostics::messages::T024;

use crate::programs::Says;

use super::{In, assert_errors, assert_types};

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

#[test]
fn a_list_or_a_map_that_may_be_null_has_no_place_to_set() {
    use In::Function;
    let may_be_null = |found| -> Says { T024::MaybeNull { found }.into() };
    assert_errors(vec![
        (
            Function,
            "mut List<number>? scores = null\n«scores[0]» = 1",
            may_be_null("List<number>?"),
        ),
        (
            Function,
            "mut Map<string, number>? counts = null\n«counts[key]» = 1",
            may_be_null("Map<string, number>?"),
        ),
    ]);
}
