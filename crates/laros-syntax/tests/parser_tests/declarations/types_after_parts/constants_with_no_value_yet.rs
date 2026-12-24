//! A value taken apart after `const`, `let` or `var` whose `=` isn't there yet, as while it's being
//! written. It's the one error that it is with the `=`, and "a declaration below an unfinished one is
//! kept whole" (Compiler → 10. The front end → The parser → Recovery).

use laros_diagnostics::Code;

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

use super::declared_in;

/// The one error of a declaration that starts with `word` at `start`. There's no value to read each
/// part from, so its advice is to give it a name.
fn has_no(start: usize, word: &str, parts: &str) -> Diag {
    let fix = if parts.starts_with('{') {
        "Give the value a type and a name first, and read its fields from it, like `todo.id`."
    } else {
        "Give the value a type and a name first, and read its items from it, like `items[0]`."
    };
    diag(
        Code::S156,
        start..start + word.len(),
        word,
        &format!("Laros has no `{word}`"),
        fix,
    )
}

/// What stands after the parts, with nothing below it that's part of the declaration.
const AFTER: [&str; 14] = [
    "",
    ":",
    ": Props",
    ": Props<{ a: string }>",
    ": { a: string }",
    ": () => void",
    ": A |",
    ": Props<",
    ": Map<string,",
    ": {",
    ": { a: string",
    ": Map<string, { a: string",
    ": [A, B",
    ": (a: string",
];

#[test]
fn a_value_taken_apart_with_no_equals_sign_yet_is_one_error_and_what_is_below_stays() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for (entry, below) in [
        (Entry::File, "record R { string s }\n"),
        (Entry::File, "component C() { <p>a</p> }\nnumber n = 1\n"),
        (Entry::Body, "number y = 2\ng(y)\n"),
        (Entry::Body, ""),
    ] {
        let alone = check(entry, below);
        assert_eq!(alone.diags, [], "{below:?}");
        let alone: Vec<_> = alone
            .root()
            .children()
            .map(|node| without_trivia(&node))
            .collect();
        for word in ["const", "let", "var"] {
            for parts in ["{ x, y: z }", "[x, z]"] {
                for after in AFTER {
                    let line = format!("{word} {parts}{after}");
                    let input = format!("{line}\n{below}");
                    let checked = check(entry, &input);
                    let stays: Vec<_> = checked
                        .root()
                        .children()
                        .skip(1)
                        .map(|node| without_trivia(&node))
                        .collect();
                    let declared = declared_in(&checked.root(), &(0..line.len()));
                    if checked.diags != [has_no(0, word, parts)]
                        || declared != ["x", "z"]
                        || stays != alone
                    {
                        wrong.push(format!(
                            "{input:?}\n  declares {declared:?}\n  {:?}",
                            checked.diags
                        ));
                    }
                    all += 1;
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// Whether the `=` below a bracket that's left open in the type is the declaration's can't be told, so
/// the advice is the one that's right for any value.
#[test]
fn a_type_with_a_bracket_left_open_before_the_value_is_part_of_the_one_error() {
    let mut wrong = Vec::new();
    let types = [
        "Map<string, { a: string>",
        "Props<{ a: string",
        "{ a: string",
        "[A, B",
        "(a: string",
    ];
    let belows = [
        (Entry::File, "record R { string s }\n"),
        (Entry::Body, "number y = 2\ng(y)\n"),
    ];
    for (entry, below) in belows {
        let alone: Vec<_> = check(entry, below)
            .root()
            .children()
            .map(|node| without_trivia(&node))
            .collect();
        for ty in types {
            let line = format!("const {{ x, y: z }}: {ty} = t");
            let input = format!("{line}\n{below}");
            let checked = check(entry, &input);
            let children = checked.root().children().skip(1);
            let stays: Vec<_> = children.map(|node| without_trivia(&node)).collect();
            let declared = declared_in(&checked.root(), &(0..line.len()));
            if checked.diags != [has_no(0, "const", "{")]
                || declared != ["x", "z"]
                || stays != alone
            {
                wrong.push(format!(
                    "{input:?}\n  declares {declared:?}\n  {:?}",
                    checked.diags
                ));
            }
        }
    }
    assert_none(&wrong, belows.len() * types.len());
}

#[test]
fn the_trees_of_values_taken_apart_with_no_equals_sign_yet() {
    let input = concat!(
        "const { id, title: heading }: Todo\n",
        "let [a, b]: Map<string, { c: string\n",
        "record R { string s }\n",
        "var { d }\n",
    );
    let error = |word: &str, parts: &str| has_no(at(input, word, 0).start, word, parts);
    assert_parse(
        "constants_taken_apart_with_no_value_yet",
        Entry::File,
        input,
        &[error("const", "{"), error("let", "["), error("var", "{")],
    );
}
