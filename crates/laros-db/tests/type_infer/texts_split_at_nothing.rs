//! `split("")` gives the single characters in JavaScript. Here `.characters` does (API reference → 1.2 `string`).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T015;

use crate::clauses::assert_errors_beside;

fn at_nothing() -> Vec<Message> {
    vec![T015::SplitAtNothing {}.into()]
}

#[test]
fn a_text_has_its_characters_without_a_split() {
    let rows = vec![
        (
            "function List<string> f(string name) { return name.split(«\"\"») }",
            at_nothing(),
        ),
        (
            "function List<string> f(string name) { return name.characters }",
            vec![],
        ),
        (
            "function string f(string name) { return name.split(«\"\"»).reversed().join(\"\") }",
            at_nothing(),
        ),
        (
            "function string f(string name) { return name.characters.reversed().join(\"\") }",
            vec![],
        ),
        (
            "function number f(string name) { return name.trim().split(«\"\"»).length }",
            at_nothing(),
        ),
        (
            "function List<string> f(string name) { return name.split(\" \") }",
            vec![],
        ),
        (
            "function List<string> f(string name, string by) { return name.split(by) }",
            vec![],
        ),
        (
            "function List<string> f(string name) { return name.split(regex(\",\\\\s*\")) }",
            vec![],
        ),
        (
            "function List<string> f(string name) { return \"\".split(\",\") }",
            vec![],
        ),
        (
            "function List<Money<Inr>> f(Money<Inr> total) { return total.split(3) }",
            vec![],
        ),
    ];
    let rows = rows
        .into_iter()
        .map(|(program, says)| ("lib/a.lr", program, says))
        .collect();
    assert_errors_beside(&[], |_| String::new(), rows);
}
