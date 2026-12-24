//! A map with its spaces as JSON has them, or none at all: "Trivia is text it skips: spaces, tabs, line
//! breaks and comments" (Compiler → 10. The front end → The lexers), so `"a":1` is an entry as `"a": 1`
//! is, and has no error.

use crate::reads_as::without_trivia;
use crate::{Entry, assert_parse, check};

/// Each value with no space after a `:`, and with one.
#[test]
fn an_entry_needs_no_space_after_its_colon() {
    for (tight, spaced) in [
        ("{ \"a\":1 }", "{ \"a\": 1 }"),
        ("{\"a\":1}", "{ \"a\": 1 }"),
        ("{\"a\":1,\"b\":2}", "{ \"a\": 1, \"b\": 2 }"),
        ("{ \"a\" :1 }", "{ \"a\": 1 }"),
        ("{ 1:2 }", "{ 1: 2 }"),
        ("{ \"a\":-1.5 }", "{ \"a\": -1.5 }"),
        ("{ \"a\":5s }", "{ \"a\": 5s }"),
        ("{ \"a\":\"b\" }", "{ \"a\": \"b\" }"),
        ("{ \"a\":\"${b}\" }", "{ \"a\": \"${b}\" }"),
        ("{ \"a\":true,\"b\":null }", "{ \"a\": true, \"b\": null }"),
        ("{ \"a\":b }", "{ \"a\": b }"),
        ("{ \"a\":!b }", "{ \"a\": !b }"),
        ("{ \"a\":(b) }", "{ \"a\": (b) }"),
        ("{ \"a\":f(1) }", "{ \"a\": f(1) }"),
        ("{ \"a\":[1,2] }", "{ \"a\": [1, 2] }"),
        ("{\"a\":{\"b\":1}}", "{ \"a\": { \"b\": 1 } }"),
        ("[{\"a\":1},{\"b\":2}]", "[{ \"a\": 1 }, { \"b\": 2 }]"),
        ("{ \"a\":if (b) 1 else 2 }", "{ \"a\": if (b) 1 else 2 }"),
        ("{ \"a\":(T t) => 1 }", "{ \"a\": (T t) => 1 }"),
        ("{ \"a\":Todo { b:1 } }", "{ \"a\": Todo { b: 1 } }"),
        ("Todo { a:1, b:\"c\" }", "Todo { a: 1, b: \"c\" }"),
        ("f(a:1, b:c)", "f(a: 1, b: c)"),
    ] {
        for place in [
            "x = §\n",
            "f(§)\n",
            "x = if (k) § else §\n",
            "run(() => §)\n",
        ] {
            let [tight, spaced] = [tight, spaced].map(|value| {
                let input = place.replace('§', value);
                let checked = check(Entry::Body, &input);
                assert_eq!(checked.diags, [], "{input:?}");
                without_trivia(&checked.root())
            });
            assert_eq!(tight, spaced, "in {place:?}");
        }
    }
}

#[test]
fn the_tree_of_a_map_written_as_json() {
    assert_parse(
        "map_written_as_json",
        Entry::Body,
        "x = {\"a\":1,\"b\":[true,{\"c\":\"d\"}]}\nx = {\n\t\"a\":1,\n\t\"b\":null\n}\n",
        &[],
    );
}
