//! The type that's written in a loop of another language, which its advice keeps. "A type that's
//! written wins over the list's name: `for (const { id }: Task of rows)` is `for (Task task of rows)`,
//! and `task.id`" (Language specification → Statements → Statements of other languages).

use laros_diagnostics::{Arg, NoteId, messages::S159};

use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error from the `word` a loop starts with to the end of its `item`, which starts at `start`. Its
/// advice is `header` and to read `field`.
fn taken_apart(start: usize, item: &str, word: &str, header: &str, field: &str) -> Diag {
    let marked = format!("{word} ({item}");
    let end = start + item.len();
    diag(
        S159 {
            word: format!("{word} ({item} of …)"),
            fix: NoteId::ReadFieldsInTheBlock.with([
                Arg::from(format!("{word} ({header}) {{ … }}")),
                Arg::from(field),
            ]),
        },
        end - marked.len()..end,
        &marked,
    )
}

/// Types by one name, and an item of each.
const TYPES: [(&str, &str); 4] = [
    ("Task", "task"),
    ("BlogPost", "blogPost"),
    ("T", "t"),
    ("Todo", "todo"),
];

/// Lists whose names would give the item another type, or none.
const LISTS: [&str; 5] = [
    "rows",
    "user.todos",
    "load()",
    "await load(1)",
    "rows.filter((Row r) => r.a)",
];

#[test]
fn a_type_after_an_items_parts_is_the_type_of_the_loop_to_write() {
    let mut wrong = Vec::new();
    for (ty, one) in TYPES {
        for list in LISTS {
            // What a list is called in Laros is the same with the type as without it.
            let of = match list {
                "load()" | "await load(1)" | "rows.filter((Row r) => r.a)" => "rows",
                path => path,
            };
            for item in ["const { id, a: b }", "{ id }", "let { id = 1, ...rest }"] {
                let input = format!("for ({item}: {ty} of {list}) {{ g(1) }}\nh()\n");
                let expected = [taken_apart(
                    5,
                    item,
                    "for",
                    &format!("{ty} {one} of {of}"),
                    &format!("{one}.id"),
                )];
                let checked = check(Entry::Body, &input);
                if checked.diags != expected {
                    wrong.push(format!("{input:?}\n  {:?}", checked.diags));
                }
                let input = format!("<ul>@for ({item}: {ty} of {list}) {{ <li>a</li> }}</ul>\n");
                let expected = [taken_apart(
                    10,
                    item,
                    "@for",
                    &format!("{ty} {one} of {of}; key {one}.id"),
                    &format!("{one}.id"),
                )];
                let checked = check(Entry::Content, &input);
                if checked.diags != expected {
                    wrong.push(format!("{input:?}\n  {:?}", checked.diags));
                }
            }
        }
    }
    assert_none(&wrong, 2 * TYPES.len() * LISTS.len() * 3);
}

#[test]
fn the_tree_of_a_loop_whose_item_has_a_type_that_its_list_does_not_name() {
    let input = "for (const { id, name: n }: Task of rows) { g(id, n) }\nh()\n";
    let item = "const { id, name: n }";
    assert_parse(
        "loop_over_a_written_type",
        Entry::Body,
        input,
        &[taken_apart(
            at(input, item, 0).start,
            item,
            "for",
            "Task task of rows",
            "task.id",
        )],
    );
}
