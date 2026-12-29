//! `new` is a word of other languages, with a row in the table of words. "None of the words is a keyword,
//! so a value or a function of yours may have the name", and what Laros writes without it has no error
//! (Language specification → Lexical structure → Keywords).

use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, check};

/// "None of the words is a keyword, so a value or a function of yours may have the name."
#[test]
fn new_is_a_name_wherever_no_class_stands_behind_it_on_its_line() {
    let checked = assert_parse(
        "new_as_a_name",
        Entry::Body,
        "a = new\nDate = b\na = new(1)\na = b.new\na = new.b\nnew = Date\na = [new, Set]\n",
        &[],
    );
    assert_eq!(checked.root().children().count(), 7);
}

/// "None of the words is a keyword, so a value or a function of yours may have the name." So `new()` calls
/// a function called `new`, and the braces of a header or of a statement below aren't its fields.
#[test]
fn a_call_of_a_function_called_new_has_no_error() {
    for (entry, input) in [
        (
            Entry::File,
            "function Todo new() { return a }\nTodo b = new()\nfunction void f() { new() }\n",
        ),
        (
            Entry::Body,
            "Todo t = new()\nt.title = \"b\"\nx = new().title\nmut Todo u = new(a, 1)\n",
        ),
        (
            Entry::Body,
            "if (new()) { a = 1 }\nwhile (new()) { a = 1 }\nfor (Todo t of new()) { g(t) }\n",
        ),
        (
            Entry::Body,
            "x = if (new()) { a } else { new() }\nx = match (new()) { A => new(); b => c }\n",
        ),
        (
            Entry::Body,
            "if (a == new())\n{\n  a = 1\n}\nx = new(() => { a = 1 })\nx = [new(), a]\n",
        ),
        (Entry::Body, "x = new()\n{}\nList<string> l = new()\n{}\n"),
        (
            Entry::Body,
            "x = Todo { title: new(), n: new().n }\nx = new(Todo { title: \"a\" })\nreturn new()\n",
        ),
        (
            Entry::Content,
            "<p>@{new()} new() \\{ a \\}</p>\n@if (new()) { <b>x</b> }\n",
        ),
    ] {
        let checked = check(entry, input);
        assert_eq!(checked.diags, [], "{input:?}");
        assert_eq!(checked.count(SyntaxKind::ERROR), 0, "{input:?}");
    }
}

/// A list called `new` has items, and Laros's own lists and sets are written with no `new`.
#[test]
fn lists_and_sets_as_laros_writes_them_have_no_error() {
    let input = concat!(
        "x = new[0]\n",
        "x = new[a.b].f()\n",
        "if (new[0]) { a = 1 }\n",
        "for (string s of new[1]) { g(s) }\n",
        "List<string> l = [\"a\", \"b\"]\n",
        "Set<string> s = Set(\"a\", \"b\")\n",
        "x = Set<string>()\n",
        "x = Set.from(l)\n",
        "Map<string, List<number>> m = { \"a\": [1, 2], \"b\": [] }\n",
        "x = [[1, 2], [3]]\n",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::INDEX_EXPR), 4);
}

/// Laros's own maps, and what looks most like C#'s entries: a map of maps, a list as a key, and a
/// comparison or a call of `new` before the braces of a block.
#[test]
fn maps_as_laros_writes_them_and_comparisons_before_a_block_have_no_error() {
    let input = concat!(
        "Map<string, number> m = { \"a\": 1, \"b\": 2 }\n",
        "Map<string, Map<string, number>> n = { \"a\": { \"b\": 1 }, c: m }\n",
        "Map<string, List<number>> l = { \"a\": [1, 2] }\n",
        "x = [[\"a\"], [\"b\"]]\n",
        "m[\"a\"] = 1\n",
        "if (a < b) { m[\"a\"] = 1 }\n",
        "while (new < b) { m[\"a\"] = 1 }\n",
        "if (Total < b && c > d) { m[\"a\"] = 1 }\n",
        "if (new(a) < b) { m[\"a\"] = 1 }\n",
        "for (string s of new()) { m[s] = 1 }\n",
        "x = new()\n",
        "[a, b].f()\n",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 5);
    assert_eq!(checked.count(SyntaxKind::MAP_ENTRY), 5);
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 1);
}

/// A record with its type arguments where the value is declared, and a comparison of a capitalized name
/// before a block.
#[test]
fn records_by_their_name_alone_and_comparisons_before_a_block_have_no_error() {
    let input = concat!(
        "Page<number> a = Page { value: 1 }\n",
        "Page<List<number>> b = Page { value: [1] }\n",
        "Pair<number, string> c = Pair { first: 1, second: \"a\" }\n",
        "x = f<number>(Page { value: 1 })\n",
        "if (Page < d) { value = 1 }\n",
        "if (Page < d && e > (f)) { value = 1 }\n",
        "x = if (new < d) { value: 1 } else { value: 2 }\n",
        "x = new < d\n",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 4);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 2);
}
