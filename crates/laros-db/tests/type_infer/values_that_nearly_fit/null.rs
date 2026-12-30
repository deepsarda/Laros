//! A value that may be `null` where there has to be one, and `null` where the type has none.

use laros_diagnostics::messages::{T010, T011};

use super::far_off;
use crate::programs::{Around, Says, assert_rows};
use crate::rows_in_a_project::assert_files;

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Point { number x }
function string load(string id) { return id }
function void show(string? id, number? n, number m, List<number> xs, List<string>? names) {
  ",
    after: "\n}\n",
};

fn maybe_null(found: &str) -> Vec<Says> {
    vec![T010::MaybeNull { found }.into()]
}

fn null_not_taken(expected: &str) -> Vec<Says> {
    vec![T010::NullNotTaken { expected }.into()]
}

#[test]
fn a_value_that_would_fit_without_its_null_is_tested_first() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "string text = load(id ?? \"none\")",
                &[
                    "id: string?",
                    "\"none\": string",
                    "id ?? \"none\": string",
                    "load(id ?? \"none\"): string",
                ],
            ),
            (
                "if (n != null) { number sum = n + 1 }",
                &[
                    "n: number?",
                    "null: number?",
                    "n != null: boolean",
                    "n: number",
                    "1: number",
                    "n + 1: number",
                ],
            ),
            (
                "number sum = (xs[0] ?? 0) + 1",
                &[
                    "xs: List<number>",
                    "0: number",
                    "xs[0]: number?",
                    "0: number",
                    "xs[0] ?? 0: number",
                    "1: number",
                    "(xs[0] ?? 0) + 1: number",
                ],
            ),
            (
                "for (string name of names ?? []) {}",
                &[
                    "names: List<string>?",
                    "[]: List<string>",
                    "names ?? []: List<string>",
                ],
            ),
            (
                "string text = \"Hi, @{id ?? \"you\"}\"",
                &[
                    "id: string?",
                    "\"you\": string",
                    "id ?? \"you\": string",
                    "\"Hi, @{id ?? \"you\"}\": string",
                ],
            ),
            // It's `false` where `id` is `null`.
            (
                "boolean empty = id == \"\"",
                &["id: string?", "\"\": string", "id == \"\": boolean"],
            ),
            ("string? text = id", &["id: string?"]),
        ],
        vec![
            ("string text = load(«id»)", maybe_null("string?")),
            ("string text = «id»", maybe_null("string?")),
            ("mut string text = \"\"\ntext = «id»", maybe_null("string?")),
            ("Point point = Point { x: «n» }", maybe_null("number?")),
            ("List<number> all = [1, «n»]", maybe_null("number?")),
            ("number sum = «n» + 1", maybe_null("number?")),
            ("number rest = 10 - «n»", maybe_null("number?")),
            ("number sum = «xs[0]» + 1", maybe_null("number?")),
            (
                "for (string name of «names») {}",
                maybe_null("List<string>?"),
            ),
            (
                "string text = \"Hi, @{«id»}\"",
                vec![
                    T011::MaybeNullInText {
                        shown: "id",
                        ty: "string?",
                    }
                    .into(),
                ],
            ),
            // Without its `null` it's still no text.
            ("string text = «n»", far_off("number?", "string")),
        ],
    );
}

#[test]
fn a_function_returns_no_null_where_its_type_has_none() {
    const IN_SHOW: Around = Around {
        path: "lib/a.lr",
        item: "show",
        before: "function string show(string? id) {\n  ",
        after: "\n}\n",
    };
    assert_rows(
        IN_SHOW,
        &[(
            "return id ?? \"none\"",
            &["id: string?", "\"none\": string", "id ?? \"none\": string"],
        )],
        vec![
            ("return «id»", maybe_null("string?")),
            ("return «null»", null_not_taken("string")),
        ],
    );
}

#[test]
fn a_list_that_may_be_null_and_a_prop_that_takes_none_are_tested_first_in_markup() {
    const IN_SHOW: Around = Around {
        path: "ui/show.component.lr",
        item: "Show",
        before: "\
component Card(string title, string? hint) { <p title=@{hint}>@{title}</p> }
component Show(string? title, List<string>? names) {
  <div>",
        after: "</div>\n}\n",
    };
    assert_rows(
        IN_SHOW,
        &[
            (
                "@for (string name of names ?? []; key name) { <p>@{name}</p> }",
                &[
                    "names: List<string>?",
                    "[]: List<string>",
                    "names ?? []: List<string>",
                    "name: string",
                    "name: string",
                ],
            ),
            // `hint` takes `null`, and so does an attribute of an element.
            ("<Card title=\"Cart\" hint=@{title} />", &["title: string?"]),
            ("<p title=@{title}>Cart</p>", &["title: string?"]),
        ],
        vec![
            (
                "@for (string name of «names»; key name) { <p>@{name}</p> }",
                maybe_null("List<string>?"),
            ),
            ("<Card title=@{«title»} />", maybe_null("string?")),
        ],
    );
}

#[test]
fn null_goes_only_where_the_type_has_a_question_mark() {
    assert_rows(
        IN_SHOW,
        &[
            ("string? text = null", &["null: string?"]),
            (
                "mut List<string>? all = names\nall = null",
                &[
                    "names: List<string>?",
                    "all: List<string>?",
                    "null: List<string>?",
                ],
            ),
            (
                "boolean missing = n == null",
                &["n: number?", "null: number?", "n == null: boolean"],
            ),
        ],
        vec![
            ("string text = «null»", null_not_taken("string")),
            (
                "mut string text = \"\"\ntext = «null»",
                null_not_taken("string"),
            ),
            ("string text = load(«null»)", null_not_taken("string")),
            (
                "Point point = Point { x: «null» }",
                null_not_taken("number"),
            ),
            ("List<string> all = «null»", null_not_taken("List<string>")),
            ("boolean missing = m == «null»", null_not_taken("number")),
            ("boolean there = m != «null»", null_not_taken("number")),
            ("boolean missing = «null» == m", null_not_taken("number")),
        ],
    );
}

/// As in TypeScript, where `null` as the default says that the parameter may be left out.
#[test]
fn a_default_of_null_needs_a_type_with_a_question_mark() {
    for (path, item, before, after) in [
        (
            "ui/a.component.lr",
            "Badge",
            "component Badge(",
            ") { <p>Hello</p> }",
        ),
        ("lib/a.lr", "load", "function void load(", ") {}"),
        ("lib/a.lr", "Todo", "record Todo { ", " }"),
    ] {
        let around = Around {
            path,
            item,
            before,
            after,
        };
        assert_rows(
            around,
            &[],
            vec![
                ("number size = «null»", null_not_taken("number")),
                ("number? size = null", vec![]),
            ],
        );
    }
}

/// "A nullable function type needs parentheses: `((number) => void)?`" (Language specification → Types → Function types).
/// A `?` behind the type is for what the function gives, so a second one there would be no Laros.
#[test]
fn a_function_that_may_be_null_has_its_type_in_parentheses() {
    let for_a_function =
        |expected: &str, nullable: &str| vec![T010::NullForAFunction { expected, nullable }.into()];
    let table =
        |ty: &str, null: &str| format!("component Table({ty} onPick = {null}) {{ <p>a</p> }}\n");
    let kept = |ty: &str, null: &str| {
        format!(
            "function void show() {{\n  mut {ty} twice = (number n) => n + n\n  twice = {null}\n}}\n"
        )
    };
    let sorts = [
        "function void sort<T>((T, T) => number? compare = «null») {}\n",
        "function void sort<T>((T, T) => number compare = «null») {}\n",
    ];
    let right = "((T, T) => number)?";
    let mended = "\
function List<T> arranged<T>(List<T> rows, ((T, T) => number)? compare = null) {
  if (compare == null) { return rows }
  return rows.sortedWith(compare)
}
";
    assert_files(
        &[],
        vec![
            (
                "lib/a.lr",
                sorts[0],
                for_a_function("(T, T) => number?", right),
            ),
            (
                "lib/a.lr",
                sorts[1],
                for_a_function("(T, T) => number", right),
            ),
            ("lib/a.lr", mended, vec![]),
            (
                "ui/a.component.lr",
                &table("() => void", "«null»"),
                for_a_function("() => void", "(() => void)?"),
            ),
            ("ui/a.component.lr", &table("(() => void)?", "null"), vec![]),
            (
                "lib/a.lr",
                &kept("(number) => number", "«null»"),
                for_a_function("(number) => number", "((number) => number)?"),
            ),
            ("lib/a.lr", &kept("((number) => number)?", "null"), vec![]),
            // This one gives a `null` at times, and is always there.
            (
                "lib/a.lr",
                "function void read((string) => number? parse = (string text) => null) {}\n",
                vec![],
            ),
        ],
    );
}
