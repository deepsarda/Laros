//! The item of a loop, as in `for (const { id }: Todo of todos)`. The error is over the parts, with the
//! `for (` that its message quotes too (docs/errors.md → What an error looks like). Its advice is the
//! loop to write (Language specification → Statements → Statements of other languages). The type is part
//! of that one mistake, and the `of` after it is the loop's.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S156, S159},
};

use crate::around::{around, assert_none};
use crate::{Diag, Entry, assert_parse, at, check, diag};

use super::{TYPE_AS_A_PARAMETER, declared_in, types};

/// Loops over `todos`, with `§` for the item, and the word that each starts with.
const PLACES: [(Entry, &str, &str); 5] = [
    (Entry::Body, "for (§ of todos) { g(1) }\nh()\n", "for"),
    (
        Entry::Body,
        "for (§ in todos) {\n  g({ a: 1 })\n}\nh()\n",
        "for",
    ),
    (
        Entry::File,
        "function void f() {\n  for (§ of todos) { g(1) }\n  h()\n}\nrecord R { string s }\n",
        "for",
    ),
    (
        Entry::Content,
        "<ul>@for (§ of todos) { <li>a</li> }</ul>\n<p>b</p>\n",
        "@for",
    ),
    (
        Entry::File,
        "component C() {\n  <ul>\n    @for (§ of todos) {\n      <li>a</li>\n    }\n  </ul>\n}\n",
        "@for",
    ),
];

/// Items taken apart, each into `x` and `z`.
const ITEMS: [&str; 4] = ["const { x, y: z }", "{ x, y: z }", "let [x, z]", "[x, z]"];

/// A loop to write: the type of its item, the item's name, and the list.
type Header = (&'static str, &'static str, &'static str);

/// The loop for a list called `todos`, and the one where what the loop is over can't be told.
const OVER_TODOS: Header = ("Todo", "todo", "todos");
const OVER_ANY: Header = ("Row", "row", "rows");

/// "A type that's written wins over the list's name" (Language specification → Statements →
/// Statements of other languages). These are the types here that Laros writes in one way, each with
/// its form, and with the item's name: a type of one word gives its own. A type taken apart is never
/// `null`, so it's written without that. Any other has to be declared first, or can't be told.
const WRITTEN: [(&str, Header); 6] = [
    ("() => void", ("() => void", "todo", "todos")),
    ("(a: string) => void", ("(string) => void", "todo", "todos")),
    ("() => () => void", ("() => () => void", "todo", "todos")),
    ("(() => void) | null", ("(() => void)", "todo", "todos")),
    ("Props?", ("Props", "props", "todos")),
    ("Props<() => void>", ("Props<() => void>", "todo", "todos")),
];

/// The loop to write for an item that has the type `ty` after it.
fn header_for(ty: &str) -> Header {
    WRITTEN
        .into_iter()
        .find_map(|(written, header)| (written == ty).then_some(header))
        .unwrap_or(OVER_TODOS)
}

/// The error from the `word` a loop starts with to the end of its `item`, which starts at `start`.
/// Its advice for fields is the loop `header`, and for an entry it's a map with the list's name.
fn taken_apart(start: usize, item: &str, word: &str, header: Header) -> Diag {
    let in_markup = word == "@for";
    let fix = if item.contains('{') {
        let (ty, one, list) = header;
        // A loop in markup has a `key`, which tells its items apart, as an `id` does.
        let key = if in_markup {
            format!("; key {one}.id")
        } else {
            String::new()
        };
        format!(
            "Write `{word} ({ty} {one} of {list}{key}) {{ … }}`, and read its fields in the block, \
             like `{one}.x`."
        )
    } else {
        let map = if header == OVER_ANY { "ages" } else { "todos" };
        let key = if in_markup { "; key e.key" } else { "" };
        format!(
            "Write `{word} (MapEntry<string, number> e of {map}.entries{key}) {{ … }}`, and read \
             `e.key` and `e.value` in the block."
        )
    };
    let marked = format!("{word} ({item}");
    let end = start + item.len();
    diag(
        S159 {
            word: format!("{word} ({item} of …)"),
            fix: &fix,
        },
        end - marked.len()..end,
        &marked,
    )
}

/// What's wrong with `item: ty` in a place, if anything: its errors aren't the one over the item, it
/// declares other names, or what stands around the type isn't what stands there without one. A type
/// that takes the `of` for its own leaves the loop without its list, and nothing else.
#[track_caller]
fn wrong_in(
    (entry, text, word): (Entry, &str, &str),
    item: &str,
    ty: &str,
    takes_of: bool,
) -> Option<String> {
    let start = text.find('§').expect("a place for the item");
    let end = start + item.len();
    let without = check(entry, &text.replace('§', item));
    assert_eq!(
        without.diags,
        [taken_apart(start, item, word, OVER_TODOS)],
        "{item:?} with no type"
    );

    let written = format!(": {ty}");
    let input = text.replace('§', &format!("{item}{written}"));
    let checked = check(entry, &input);
    let header = if takes_of { OVER_ANY } else { header_for(ty) };
    let expected = [taken_apart(start, item, word, header)];
    // ` in todos` is as long.
    let list = if takes_of { " of todos".len() } else { 0 };
    let declared = declared_in(&checked.root(), &(start..end + written.len()));
    let stays = around(&checked.root(), &(end..end + written.len() + list))
        == around(&without.root(), &(end..end + list));
    if checked.diags == expected && declared == ["x", "z"] && stays {
        return None;
    }
    Some(format!(
        "{input:?}\n  declares {declared:?}, the rest stays: {stays}\n  {:?}",
        checked.diags
    ))
}

/// Every item in every place, each with every one of `types`.
#[track_caller]
fn assert_one_error(types: impl Iterator<Item = &'static str>, takes_of: bool) {
    let mut wrong = Vec::new();
    let mut all = 0;
    for ty in types {
        for place in PLACES {
            for item in ITEMS {
                wrong.extend(wrong_in(place, item, ty, takes_of));
                all += 1;
            }
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn a_type_after_the_parts_of_a_loops_item_is_part_of_the_one_error_and_the_loop_stays() {
    assert_one_error(types().chain(["Todo", TYPE_AS_A_PARAMETER]), false);
}

/// What an error says to write has no error of its own.
#[test]
fn every_loop_that_is_the_advice_for_a_written_type_reads_without_an_error() {
    for (_, (ty, one, list)) in WRITTEN {
        for (entry, text) in [
            (
                Entry::Body,
                format!("for ({ty} {one} of {list}) {{ g({one}) }}\n"),
            ),
            (
                Entry::Content,
                format!("@for ({ty} {one} of {list}; key {one}.id) {{ <p>a</p> }}\n"),
            ),
        ] {
            assert_eq!(check(entry, &text).diags, [], "{text:?}");
        }
    }
}

#[test]
fn a_type_that_lacks_a_close_ends_at_the_loops_of() {
    let types = [
        "Props<{ a: string }",
        "Props<Map<string, A>",
        "A extends B ? C",
        "<T",
    ];
    assert_one_error(types.into_iter(), false);
}

/// A type goes on with the next word after these, and an `of` or an `in` can be a type's name.
#[test]
fn a_type_that_breaks_off_in_a_loop_costs_no_more_than_the_loops_list() {
    let types = [
        "",
        "Props<{ a: string",
        "Props<",
        "{ a: string",
        "{ a: string }[",
        "[A, B",
        "A |",
        "A extends B ?",
        "() =>",
        "typeof",
    ];
    assert_one_error(types.into_iter(), true);
}

/// "A type that's written wins over the list's name" (Language specification → Statements →
/// Statements of other languages), and an item with a name of its own keeps it.
#[test]
fn an_item_with_its_own_name_and_a_type_keeps_both_in_the_advice() {
    let names = ["task", "x", "blogPost"];
    let types = ["Task", "BlogPost", "T", "Map<string, Task>"];
    let lists = ["rows", "user.todos", "await load(1)", "Object.values(rows)"];
    let mut wrong = Vec::new();
    for word in ["const", "let", "var"] {
        for name in names {
            for ty in types {
                for list in lists {
                    let input =
                        format!("for ({word} {name}: {ty} of {list}) {{ g({name}) }}\nh()\n");
                    let expected = [diag(
                        S156 {
                            word,
                            fix: NoteId::WriteOneLike.with([
                                Arg::from(NoteId::AType),
                                Arg::from(format!("{ty} {name}")),
                            ]),
                        },
                        5..5 + word.len(),
                        word,
                    )];
                    let checked = check(Entry::Body, &input);
                    if checked.diags != expected
                        || declared_in(&checked.root(), &(0..input.len())) != [name]
                    {
                        wrong.push(format!("{input:?}\n  {:?}", checked.diags));
                    }
                }
            }
        }
    }
    assert_none(&wrong, 3 * names.len() * types.len() * lists.len());
}

#[test]
fn the_trees_of_loops_with_types_after_their_parts() {
    let input = concat!(
        "for (const { x, y: z }: Todo of todos) { g(x, z) }\n",
        "for (let [x, z]: [string, { a: string }] of todos) { g(z) }\n",
        "for ({ x }: ReturnType<typeof load>[\"a\"] in todos) { g(x) }\n",
        "h()\n",
    );
    let error = |item: &str| taken_apart(at(input, item, 0).start, item, "for", OVER_TODOS);
    assert_parse(
        "loops_with_types_after_their_parts",
        Entry::Body,
        input,
        &[
            error("const { x, y: z }"),
            error("let [x, z]"),
            error("{ x }"),
        ],
    );
    let input = concat!(
        "<ul>\n",
        "  @for (const { x }: Props<{ a: string }> & { b: () => void } of todos) {\n",
        "    <li>@{x}</li>\n",
        "  }\n",
        "</ul>\n",
    );
    let item = "const { x }";
    assert_parse(
        "loop_in_markup_with_a_type_after_its_parts",
        Entry::Content,
        input,
        &[taken_apart(
            at(input, item, 0).start,
            item,
            "@for",
            OVER_TODOS,
        )],
    );
}
