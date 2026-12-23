//! A loop's item taken apart with TypeScript's type after it: `for (const { id }: Todo of todos)`.
//! "The names in it count as declared, so their uses give no error of their own" (Language
//! specification → Declarations → The order of parts), in the loop's block and not below it. The type
//! is part of the one error, so nothing in it is looked up, and the list after it is.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, unknown};

/// How Laros writes a type in the loop of the advice, where it has a form for it, and the item's name
/// there, where the type gives one: "A type that's written wins over the list's name" (Language
/// specification → Statements → Statements of other languages).
type Written = Option<(&'static str, Option<&'static str>)>;

/// Types that no project here declares, some of them with `wrong1` as a field or a parameter, and how
/// Laros writes each.
const TYPES: [(&str, Written); 12] = [
    ("Missing", Some(("Missing", Some("missing")))),
    (
        "missing.Missing",
        Some(("missing.Missing", Some("missing"))),
    ),
    ("Missing[]", Some(("List<Missing>", None))),
    ("typeof missing", None),
    ("keyof typeof missing", None),
    ("Missing<{ wrong1: string }>", None),
    ("Missing & { wrong1: string }", None),
    ("[Missing, { wrong1: string }]", None),
    (
        "(wrong1: Missing) => void",
        Some(("(Missing) => void", None)),
    ),
    ("({ wrong1 }: Missing) => { a: string }", None),
    (
        "Missing extends { wrong1: infer T } ? T : missing.Missing",
        None,
    ),
    ("{\n    wrong1: string\n    b?: number\n  }", None),
];

/// The type and the name of the item in the loop to write, for an item with the type `written` in a
/// list whose name alone would give `from_the_list`.
fn item_to_write(
    written: Written,
    from_the_list: (&'static str, &'static str),
) -> (&'static str, &'static str) {
    match written {
        Some((ty, one)) => (ty, one.unwrap_or(from_the_list.1)),
        None => from_the_list,
    }
}

/// The parts of an item, which declare `id` and `heading`.
const ITEMS: [&str; 4] = [
    "const { id, title: heading }",
    "{ id, title: heading }",
    "let [id, heading]",
    "[id, heading]",
];

/// Loops over `posts`, with `§` for the item and `¤` where names are read, and below the loop.
const LOOPS: [(&str, &str, &str); 2] = [
    (
        "lib/a.lr",
        "function void f(List<string> posts) {\n  for (§ of posts) { log.info(¤) }\n  log.info(posts, «heading»)\n}\n",
        "for",
    ),
    (
        "components/a.component.lr",
        "component A(List<string> posts) {\n  <ul>@for (§ of posts) { <li>@{id} @{¤}</li> }</ul>\n  <p>@{«heading»}</p>\n}\n",
        "@for",
    ),
];

/// The one error over `item` in a loop over `posts` that starts with `word`. Its advice for fields is
/// a loop whose item is `one`, of the type `ty`.
fn taken_apart(item: &str, word: &str, (ty, one): (&str, &str)) -> Expected {
    let in_markup = word == "@for";
    let fix = if item.contains('{') {
        let key = if in_markup {
            format!("; key {one}.id")
        } else {
            String::new()
        };
        format!(
            "Write `{word} ({ty} {one} of posts{key}) {{ … }}`, and read its fields in the block, \
             like `{one}.id`."
        )
    } else {
        let key = if in_markup { "; key e.key" } else { "" };
        format!(
            "Write `{word} (MapEntry<string, number> e of posts.entries{key}) {{ … }}`, and read \
             `e.key` and `e.value` in the block."
        )
    };
    let message = format!("Laros has no `{word} ({item} of …)`");
    error(Code::S159, &message, &fix)
}

#[test]
fn only_the_names_before_the_type_are_declared_by_a_loop_and_only_in_its_block() {
    for (ty, written) in TYPES {
        let to_write = item_to_write(written, ("Post", "post"));
        for item in ITEMS {
            for (path, text, word) in LOOPS {
                println!("{item}: {ty} in {path}");
                let file = text.replace('§', &format!("«{item}»: {ty}"));
                let below = unknown("heading", None);
                let right = file.replace('¤', "heading");
                assert_errors(
                    &[(path, &right)],
                    &[taken_apart(item, word, to_write), below.clone()],
                );
                let wrong = file.replace('¤', "«wrong1»");
                assert_errors(
                    &[(path, &wrong)],
                    &[
                        taken_apart(item, word, to_write),
                        unknown("wrong1", None),
                        below,
                    ],
                );
            }
        }
    }
}

/// The list is code of its own, and a name in it is looked up as ever.
#[test]
fn a_wrong_name_after_the_type_is_a_second_error() {
    for (ty, written) in TYPES {
        println!("{ty}");
        let source = format!(
            "function void f() {{\n  for («const {{ id }}»: {ty} of «wrong1») {{ log.info(id) }}\n}}\n"
        );
        let (ty, one) = item_to_write(written, ("Item", "item"));
        let fix = format!(
            "Write `for ({ty} {one} of wrong1) {{ … }}`, and read its fields in the block, like \
             `{one}.id`."
        );
        let loop_error = error(Code::S159, "Laros has no `for (const { id } of …)`", &fix);
        assert_errors(
            &[("lib/a.lr", &source)],
            &[loop_error, unknown("wrong1", None)],
        );
    }
}
