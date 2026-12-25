//! `let a = 1, b = 2`, `let a, b`, and with `const` or `var`: "A declaration for each, on a line of
//! its own: `mut number a = 1` and `mut number b = 2`. It's one error, and every name counts as
//! declared" (Language specification → Declarations → The order of parts).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::several_names_after_one_type::{WITH_A_TYPE, one_name_only};
use crate::around::{assert_none, differs};
use crate::{Diag, EXPORTS, Entry, assert_parse, at, check, diag};

/// What's written after the word, and the declaration of each name in Laros. `…` stands where the
/// code doesn't tell a type, and for a value that isn't written or that stays as it was.
const SEVERAL: [(&str, &[&str]); 14] = [
    ("a = 1, b = 2", &["number a = 1", "number b = 2"]),
    ("a, b", &["… a = …", "… b = …"]),
    ("a = 1, b", &["number a = 1", "… b = …"]),
    ("a, b = 1", &["… a = …", "number b = 1"]),
    (
        "a = 1, b = \"x\", c = true",
        &["number a = 1", "string b = \"x\"", "boolean c = true"],
    ),
    (
        "a = 1,\n    b = 2,\n    c",
        &["number a = 1", "number b = 2", "… c = …"],
    ),
    ("a = 1\n  , b = 2", &["number a = 1", "number b = 2"]),
    (
        "a: number = 1, b: string = \"x\"",
        &["number a = 1", "string b = \"x\""],
    ),
    (
        "a: string[] = [], b: Todo | null = null",
        &["List<string> a = []", "Todo? b = null"],
    ),
    // The advice writes the double quotes already, so the single ones are no error of their own.
    (
        "a = 'x', b = 'y'",
        &["string a = \"x\"", "string b = \"y\""],
    ),
    ("a = 0, b = xs.length", &["number a = 0", "… b = …"]),
    // A comma inside a value isn't one between two names.
    (
        "a = f(1, 2), b = [1, 2], c = { d: 1, e: 2 }",
        &["… a = …", "List<number> b = …", "… c = …"],
    ),
    ("a: any = 1, b = 2", &["number a = 1", "number b = 2"]),
    // Nor is one in what an arrow function shows.
    (
        "a = () => <b>x, y</b>, b = 2",
        &["function Markup a() { … }", "number b = 2"],
    ),
];

/// Where a value is declared, and whether one that changes is a `mut` there: a file's own values
/// never change.
pub(super) const PLACES: [(Entry, &str, bool); 9] = [
    (
        Entry::File,
        "number n = 1\n§\nrecord R { string s }\n",
        false,
    ),
    (Entry::File, "§;\nrecord R { string s }\n", false),
    (
        Entry::File,
        "store S {\n  §\n  mut number n = 1\n}\nnumber m = 1\n",
        true,
    ),
    (
        Entry::File,
        "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
        true,
    ),
    (
        Entry::File,
        "page Home() {\n  <p>a</p>\n  §\n  <p>b</p>\n}\n",
        true,
    ),
    (
        Entry::File,
        "component A(boolean z) {\n  if (z) {\n    §\n    <p>a</p>\n  }\n}\n",
        true,
    ),
    (Entry::Body, "§\ny = 2\n", true),
    (Entry::Body, "if (a) { § }\ny = 2\n", true),
    (Entry::Body, "f(() => {\n  §\n  g()\n})\n", true),
];

const WORDS: [&str; 3] = ["const", "let", "var"];

/// The one error over all of `written`, which starts at `start` with `word`.
fn one_for_each(start: usize, written: &str, word: &str, declarations: &[String]) -> Diag {
    let quoted: Vec<String> = declarations.iter().map(|d| format!("`{d}`")).collect();
    let (last, others) = quoted.split_last().expect("a declaration");
    diag(
        Code::S156,
        start..start + written.len(),
        written,
        &format!("Laros has no `{word}`"),
        &format!(
            "Write a declaration for each: {} and {last}.",
            others.join(", ")
        ),
    )
}

/// The declarations as `word` has them: only what `const` declares never changes, and a function,
/// which has no `mut`.
fn kept_by(word: &str, may_change: bool, declarations: &[&str]) -> Vec<String> {
    let changes = may_change && word != "const";
    let kept = if changes { "mut " } else { "" };
    declarations
        .iter()
        .map(|d| {
            let kept = if d.starts_with("function ") { "" } else { kept };
            format!("{kept}{d}")
        })
        .collect()
}

/// Each word with each row, in each place: the place, whether it's a `mut` there, the word, what's
/// written, and the declarations.
fn all() -> impl Iterator<Item = ((Entry, &'static str), &'static str, String, Vec<String>)> {
    PLACES.iter().flat_map(|&(entry, text, may_change)| {
        WORDS.iter().flat_map(move |&word| {
            SEVERAL.iter().map(move |(names, declarations)| {
                let written = format!("{word} {names}");
                let declarations = kept_by(word, may_change, declarations);
                ((entry, text), word, written, declarations)
            })
        })
    })
}

#[test]
fn several_names_after_one_word_are_one_error_that_writes_a_declaration_for_each() {
    let mut wrong = Vec::new();
    for (place, word, written, declarations) in all() {
        wrong.extend(differs(place, &written, "number a = 1", |start| {
            one_for_each(start, &written, word, &declarations)
        }));
    }
    assert_none(&wrong, all().count());
}

/// The names that `written` declares in the `§` of `text`, in the order they're written.
pub(super) fn names_declared((entry, text): (Entry, &str), written: &str) -> Vec<String> {
    let start = text.find('§').expect("a place for the names");
    check(entry, &text.replace('§', written))
        .root()
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::NAME_DEF)
        .filter(|name| {
            let at = usize::from(name.text_range().start());
            (start..start + written.len()).contains(&at)
        })
        .map(|name| name.text().to_string())
        .collect()
}

/// "Every name counts as declared": each is a name of a declaration, in the order they're written.
#[test]
fn every_name_is_declared() {
    let mut wrong = Vec::new();
    for (place, _, written, declarations) in all() {
        let declared = names_declared(place, &written);
        if declared != ["a", "b", "c"][..declarations.len()] {
            wrong.push(format!("{written:?} in {:?}\n  {declared:?}", place.1));
        }
    }
    assert_none(&wrong, all().count());
}

/// The advice is to be pasted where it tells everything, so it's valid there, a line for each.
#[test]
fn the_declarations_that_are_advised_are_valid() {
    let mut count = 0;
    for ((entry, text), _, _, declarations) in all() {
        if declarations.iter().any(|d| d.contains('…')) {
            continue;
        }
        count += 1;
        let right = text.replace('§', &declarations.join("\n"));
        assert_eq!(check(entry, &right).diags, [], "{right}");
    }
    assert_eq!(count, 7 * PLACES.len() * WORDS.len());
}

/// "A `let`, `const` or `var` with no value gets one in its advice, since what the advice writes has
/// to compile": its type's empty value, "and `…` where the type has none" (Declarations → Scope).
#[test]
fn a_name_with_a_type_and_no_value_gets_its_types_empty_value() {
    let rows: [(&str, &[&str]); 7] = [
        (
            "a: number, b: string, c: string[]",
            &["number a = 0", "string b = \"\"", "List<string> c = []"],
        ),
        ("a: Foo, b: Bar", &["Foo a = …", "Bar b = …"]),
        (
            "a: string | null, b: Array<Todo>",
            &["string? a = null", "List<Todo> b = []"],
        ),
        ("a: boolean, b", &["boolean a = false", "… b = …"]),
        ("a, b: number", &["… a = …", "number b = 0"]),
        (
            "a: (string | null)[], b: Todo | undefined",
            &["List<string?> a = []", "Todo? b = null"],
        ),
        (
            "a: Array<Todo[]>,\n    b: Foo = make()",
            &["List<List<Todo>> a = []", "Foo b = …"],
        ),
    ];
    let mut wrong = Vec::new();
    for (entry, text, may_change) in PLACES {
        for word in WORDS {
            for (names, empty) in rows {
                let written = format!("{word} {names}");
                let declarations = kept_by(word, may_change, empty);
                wrong.extend(differs((entry, text), &written, "number a = 1", |start| {
                    one_for_each(start, &written, word, &declarations)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * WORDS.len() * rows.len());
}

/// In a component's body a line of words is text that lost its tag, whatever its first word and its
/// commas are.
#[test]
fn a_line_of_words_that_starts_with_let_is_text_in_the_wrong_place() {
    for line in [
        "let there be light, and more",
        "let us begin, he said",
        "let a: string and b, too",
    ] {
        let input = format!("component A() {{\n  {line}\n  <p>a</p>\n}}\n");
        let expected = diag(
            Code::S024,
            at(&input, line, 0),
            line,
            &format!("`{line}` is text in the wrong place: a body's top level is code"),
            &format!(
                "Put it inside a tag, like <p>{line}</p>, or write it as a string: \"{line}\"."
            ),
        );
        assert_eq!(check(Entry::File, &input).diags, [expected]);
    }
}

/// "A whole part that stays as it was written may stand as `…`" (Compiler → 12. Diagnostics → How a
/// message's text is put together, rule 4). So a slip in such a value is still there afterwards. It's
/// recorded with its own error, like the one in a value that the advice writes, and shows when the
/// declarations are right.
#[test]
fn a_value_that_the_advice_leaves_as_it_was_keeps_its_own_error() {
    let input = "let a = f('x'), b = 'y'\n";
    let declarations = one_for_each(
        0,
        input.trim_end(),
        "let",
        &["mut … a = …".to_owned(), "mut string b = \"y\"".to_owned()],
    );
    let quotes = |name: &str| {
        let written = format!("'{name}'");
        let right = format!("\"{name}\"");
        diag(
            Code::S006,
            at(input, &written, 0),
            &written,
            &format!("strings use double quotes, and {written} uses single ones"),
            &format!("Write {right}. laros fix writes it."),
        )
        .safe(&right)
    };
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, std::slice::from_ref(&declarations));
    assert_eq!(checked.found, [declarations, quotes("x"), quotes("y")]);
}

/// A word of JavaScript's in front is the mistake that's named, and the advice has the type.
#[test]
fn several_names_after_a_word_and_a_type_are_the_words_one_error() {
    let mut wrong = Vec::new();
    for (entry, text, may_change) in PLACES {
        for word in WORDS {
            for (ty, names, declarations) in WITH_A_TYPE {
                let written = format!("{word} {ty} {names}");
                let declarations = kept_by(word, may_change, declarations);
                wrong.extend(differs((entry, text), &written, "number a = 1", |start| {
                    one_for_each(start, &written, word, &declarations)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * WORDS.len() * WITH_A_TYPE.len());
}

/// JavaScript's `export` is for every name behind it: "the same, with `export` on each line where the file
/// takes one".
#[test]
fn an_export_in_front_is_on_each_line_of_the_advice_where_the_file_takes_one() {
    let mut wrong = Vec::new();
    let mut all = 0;
    let places = [
        "number n = 1\n§\nrecord R { string s }\n",
        "§;\nrecord R { string s }\n",
    ];
    for (entry, export) in EXPORTS {
        let on_each = |declarations: &[&str]| -> Vec<String> {
            declarations
                .iter()
                .map(|d| format!("{export}{d}"))
                .collect()
        };
        let right = format!("{export}number a = 1");
        for text in places {
            for (names, declarations) in SEVERAL {
                for word in WORDS {
                    all += 1;
                    let behind = format!("{word} {names}");
                    let written = format!("export {behind}");
                    wrong.extend(differs((entry, text), &written, &right, |start| {
                        let start = start + "export ".len();
                        one_for_each(start, &behind, word, &on_each(declarations))
                    }));
                }
            }
            for (ty, names, declarations) in WITH_A_TYPE {
                all += 1;
                let behind = format!("{ty} {names}");
                let written = format!("export {behind}");
                wrong.extend(differs((entry, text), &written, &right, |start| {
                    let start = start + "export ".len();
                    one_name_only(start, &behind, &on_each(declarations))
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

/// A comma inside one value, or between two parameters, stands between no two names.
#[test]
fn a_comma_that_stands_between_no_two_names_is_no_error() {
    for input in [
        "number a = f(1, 2)\n",
        "List<number> a = [1, 2]\n",
        "Map<string, number> a = { \"b\": 1, \"c\": 2 }\n",
        "(number, number) => number a = (number b, number c) => b + c\n",
        "function void f(number a, number b) { g(a, b) }\n",
        "record R { number a = 1, number b = 2 }\n",
    ] {
        assert_eq!(check(Entry::File, input).diags, [], "{input}");
    }
}

#[test]
fn the_trees_of_several_declarations_in_one() {
    let input = concat!(
        "const a = 1, b = 'x'\n",
        "component A() {\n",
        "  let open = false, <!-- whether it shows -->\n",
        "    size: number = 1,\n",
        "    items = [1, 2];\n",
        "  <p>@{size}</p>\n",
        "}\n",
        "number n = 1\n",
    );
    let error = |written: &str, word, declarations: &[&str]| {
        let declarations: Vec<String> = declarations.iter().map(|&d| d.to_owned()).collect();
        one_for_each(at(input, written, 0).start, written, word, &declarations)
    };
    assert_parse(
        "several_declarations_in_one",
        Entry::File,
        input,
        &[
            error(
                "const a = 1, b = 'x'",
                "const",
                &["number a = 1", "string b = \"x\""],
            ),
            error(
                "let open = false, <!-- whether it shows -->\n    size: number = 1,\n    items = [1, 2]",
                "let",
                &[
                    "mut boolean open = false",
                    "mut number size = 1",
                    "mut List<number> items = …",
                ],
            ),
        ],
    );
}
