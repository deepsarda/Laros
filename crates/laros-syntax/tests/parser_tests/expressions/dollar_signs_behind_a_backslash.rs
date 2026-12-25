//! A `\$` in a string, which JavaScript has for the text `${`. In Laros a `$` means nothing by itself, so
//! it's no escape: a `$` alone needs no `\`, and a `${` that's text has its `\` in front of the braces
//! (Language specification → Lexical structure → Literals → Strings, the printed errors). In a regular
//! expression, the `\` may be the pattern's own. So both are told, and the edit is only a quick fix.

use laros_diagnostics::Code;
use laros_syntax::SyntaxNode;
use laros_syntax::ast::{AstNode, StringExpr, StringPart};

use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Strings of every form, in the places they stand, with `§` for what's between the quotes.
const STRINGS: [(Entry, &str); 11] = [
    (Entry::Body, "x = \"§\"\ny = 1\n"),
    (Entry::Body, "x = \"\"\"\n  §\n  \"\"\"\ny = 1\n"),
    (Entry::Body, "x = sql\"§\"\ny = 1\n"),
    (Entry::Body, "x = sql\"\"\"\n  §\n  \"\"\"\ny = 1\n"),
    (Entry::Body, "f(1, \"§\")\ny = 1\n"),
    (Entry::Body, "x = match (a) {\n  \"§\" => 1\n  _ => 2\n}\n"),
    (Entry::File, "record R {\n  string s = \"§\"\n}\n"),
    (Entry::File, "import { a } from \"§\"\nnumber x = 1\n"),
    (Entry::File, "test \"§\" { assert 1 == 1 }\n"),
    (Entry::Content, "<p title=@{\"§\"}>z</p>\n"),
    (Entry::Content, "<p title=\"@{f(\"§\")} b\">z</p>\n"),
];

/// The error of the `\$` at `start`, with no `{` behind it.
fn alone(start: usize) -> Diag {
    diag(
        Code::S009,
        start..start + 2,
        "\\$",
        "A `$` doesn't need a `\\` in front",
        "Write just the `$`.\nFor a `\\` in front of the `$`, as in a pattern, write `\\\\$`.",
    )
    .not_safe("$")
}

/// The error of the `\$` at `start`, in front of a `{`. The edit writes `right` for `written`.
fn before_a_brace(start: usize, written: &str, right: &str) -> Diag {
    diag(
        Code::S009,
        start..start + 2,
        "\\$",
        "To write the text `${`, the `\\` goes in front of the braces, not in front of the `$`",
        "Write `$\\{` and `\\}`, for example: `\"$\\{name\\}\"`.\nFor a pattern that looks for the text \
         `${`, write `\\\\$\\\\{` and `\\\\}`, for example: `regex(\"\\\\$\\\\{name\\\\}\")`.",
    )
    .not_safe_over(start..start + written.len(), right)
}

/// The value of the first string in `root`, with each value it inserts as `→`.
fn first_string(root: &SyntaxNode) -> String {
    let string = root.descendants().find_map(StringExpr::cast);
    let parts = string.expect("a string").value().parts;
    let read = |part: StringPart| match part {
        StringPart::Text(text) => text,
        StringPart::Hole(_) => "→".to_owned(),
    };
    parts.into_iter().map(read).collect()
}

/// What's wrong with `written` in the string of `place`, if anything: its one error isn't `expected`, which
/// is given where `written` starts, or what its quick fix writes has an error or isn't `text`.
fn reads_otherwise(
    (entry, place): (Entry, &str),
    written: &str,
    text: &str,
    expected: impl Fn(usize) -> Diag,
) -> Option<String> {
    let input = place.replace('§', written);
    let expected = expected(place.find('§').expect("a place for the text"));
    let found = check(entry, &input).diags;
    if found != [expected.clone()] {
        return Some(format!("{input:?}\n  {found:?}"));
    }
    let mut mended = input;
    let over = expected.over.clone().unwrap_or(expected.at.clone());
    mended.replace_range(over, expected.written().expect("an edit"));
    let mended = check(entry, &mended);
    let shown = first_string(&mended.root());
    (!mended.diags.is_empty() || shown != text)
        .then(|| format!("{:?}\n  shows {shown:?}", mended.root().text().to_string()))
}

#[test]
fn a_backslash_before_a_dollar_alone_is_one_error_and_its_fix_leaves_it_out() {
    let mut wrong = Vec::new();
    let rows = [
        // The text before the `\$`, what's behind it, and what the whole shows once it's mended.
        ("", "", "$"),
        ("", "5", "$5"),
        ("a ", " b", "a $ b"),
        ("$", "$", "$$$"),
        ("", " {name}", "$ {name}"),
        ("", "\\{name\\}", "${name}"),
        ("", "@", "$@"),
        ("\\\\", "5", "\\$5"),
        ("\\n", "\\n", "\n$\n"),
        ("{", "}", "{$}"),
    ];
    for place in STRINGS {
        for (before, behind, text) in rows {
            let written = format!("{before}\\${behind}");
            wrong.extend(reads_otherwise(place, &written, text, |start| {
                alone(start + before.len())
            }));
        }
    }
    assert_none(&wrong, STRINGS.len() * rows.len());
}

/// With the `\` twice, as the errors say for a pattern, the pattern gets it.
#[test]
fn two_backslashes_before_a_dollar_write_the_one_of_a_pattern() {
    for (entry, place) in STRINGS {
        for (written, text) in [("\\\\$5", "\\$5"), ("\\\\$\\\\{name\\\\}", "\\$\\{name\\}")] {
            let checked = check(entry, &place.replace('§', written));
            assert_eq!(checked.diags, [], "{written} in {place}");
            assert_eq!(first_string(&checked.root()), text, "{written} in {place}");
        }
    }
}

/// The text is the one that JavaScript shows, whatever stands in the braces.
#[test]
fn a_backslash_before_a_dollar_and_a_brace_is_one_error_whose_fix_moves_it() {
    let mut wrong = Vec::new();
    let rows = [
        // The text before, what the edit replaces, what it writes, what's behind, and what it all shows.
        ("", "\\${name}", "$\\{name\\}", "", "${name}"),
        ("a ", "\\${name}", "$\\{name\\}", " b", "a ${name} b"),
        ("", "\\${}", "$\\{\\}", "", "${}"),
        ("", "\\${a.b + 1}", "$\\{a.b + 1\\}", "c", "${a.b + 1}c"),
        ("", "\\${@name}", "$\\{@name\\}", "", "${@name}"),
        ("$", "\\${name}", "$\\{name\\}", "", "$${name}"),
        ("\\\\", "\\${name}", "$\\{name\\}", "", "\\${name}"),
        ("{", "\\${name}", "$\\{name\\}", "}", "{${name}}"),
        // With no `}` straight behind the code, only the `{` needs its `\`.
        ("", "\\${", "$\\{", "", "${"),
        ("", "\\${", "$\\{", "name", "${name"),
        ("", "\\${", "$\\{", "a {b} c}", "${a {b} c}"),
        ("", "\\${", "$\\{", "a\\n}", "${a\n}"),
        ("", "\\${", "$\\{", "name\\}", "${name}"),
    ];
    for place in STRINGS {
        for (before, over, right, behind, text) in rows {
            let written = format!("{before}{over}{behind}");
            wrong.extend(reads_otherwise(place, &written, text, |start| {
                before_a_brace(start + before.len(), over, right)
            }));
        }
    }
    assert_none(&wrong, STRINGS.len() * rows.len());
}

/// A string may insert values beside it. They stay values, and hold no part of the error.
#[test]
fn a_value_beside_a_backslash_and_a_dollar_stays_a_value() {
    let mut wrong = Vec::new();
    let inserts = |(_, place): &&(Entry, &str)| {
        !["import ", "test ", "match "]
            .iter()
            .any(|word| place.contains(word))
    };
    let places: Vec<_> = STRINGS.iter().filter(inserts).collect();
    for place in &places {
        wrong.extend(reads_otherwise(**place, "\\$@{name}", "$→", alone));
        wrong.extend(reads_otherwise(
            **place,
            "@{name}\\$@{b}",
            "→$→",
            |start| alone(start + "@{name}".len()),
        ));
        let (over, right) = ("\\${a}", "$\\{a\\}");
        wrong.extend(reads_otherwise(
            **place,
            "@{b}\\${a}@{c}",
            "→${a}→",
            |start| before_a_brace(start + "@{b}".len(), over, right),
        ));
        // The code has a value in it, so its `}` isn't looked for.
        wrong.extend(reads_otherwise(
            **place,
            "\\${a @{b} c}",
            "${a → c}",
            |start| before_a_brace(start, "\\${", "$\\{"),
        ));
    }
    assert_none(&wrong, places.len() * 4);
}

#[test]
fn the_tree_of_strings_with_a_backslash_before_a_dollar() {
    let input = concat!(
        "a = \"costs \\$5\"\n",
        "b = \"\\$@{price}\"\n",
        "c = \"\\${name}\"\n",
        "d = \"\"\"\n",
        "  \\${name}\n",
        "  \"\"\"\n",
    );
    let nth = |nth| at(input, "\\$", nth).start;
    assert_parse(
        "strings_with_a_backslash_before_a_dollar",
        Entry::Body,
        input,
        &[
            alone(nth(0)),
            alone(nth(1)),
            before_a_brace(nth(2), "\\${name}", "$\\{name\\}"),
            before_a_brace(nth(3), "\\${name}", "$\\{name\\}"),
        ],
    );
}
