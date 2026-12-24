//! A `${ }` in a string, a tagged string, and either over several lines between `"""`: "`interpolation =
//! "${" Expression "}"`" (Language specification → Lexical structure → Literals → Strings).

use super::{PLAIN, all_values, inside};
use crate::around::{around, assert_none};
use crate::{Entry, assert_parse, check};

/// A string's start up to the hole, and its end.
pub(super) const STRINGS: [(&str, &str); 9] = [
    ("\"", "\""),
    ("\"j ", "\""),
    ("\"${a} ", "\""),
    ("\"${f(\"a\")}", "\""),
    ("css\"", "\""),
    ("css\"color: ${a}; ", "\""),
    ("\"\"\"\n  ", "\n  \"\"\""),
    ("\"\"\"\n  j ${a}\n  \"k\" ", "\n  l\n  \"\"\""),
    ("css\"\"\"\n  ", "\n  \"\"\""),
];

/// What stands between the hole and the string's end.
pub(super) const BEHIND: [&str; 9] = [
    "",
    " k",
    "k",
    " > k",
    "; color: red",
    " it's k",
    "${c}",
    " ${c}",
    " ${gql\"c\"} l",
];

/// Code with `§` for the string.
const PLACES: [(Entry, &str); 6] = [
    (Entry::Body, "x = §\ny = \"a\"\n"),
    (Entry::Body, "x = §; y = \"a\"\n"),
    (Entry::Body, "g(§, \"b\")\ny = \"a\"\n"),
    (Entry::Body, "x = § ?? \"b\"\ny = \"a\"\n"),
    (Entry::File, "string s = §\nstring t = \"a\"\n"),
    (
        Entry::File,
        "component C(string b) {\n  string s = §\n  <p title=\"a\">w</p>\n}\nstring t = \"a\"\n",
    ),
];

/// How `code` is read as a value with no quotes around it.
pub(super) fn read_in_parentheses(code: &str) -> Vec<String> {
    let input = format!("x = ({code})\n");
    let checked = check(Entry::Body, &input);
    assert_eq!(checked.diags, [], "{input:?}");
    inside(
        &checked.root(),
        &("x = (".len().."x = (".len() + code.len()),
    )
}

/// What's wrong with a hole of each value before each text in each string, in the `§` of `place`.
fn wrong_in((entry, text): (Entry, &str), strings: &[(&str, &str)]) -> Vec<String> {
    let place = text.find('§').expect("a place for the string");
    let read_alone: Vec<Vec<String>> = all_values().map(read_in_parentheses).collect();
    let mut wrong = Vec::new();
    for (open, close) in strings {
        for behind in BEHIND {
            let with = |code: &str| text.replace('§', &format!("{open}${{{code}}}{behind}{close}"));
            let start = place + open.len() + "${".len();
            let whole = check(entry, &with(PLAIN));
            assert_eq!(whole.diags, [], "{behind:?} in {open:?} in {text:?}");
            let whole = around(&whole.root(), &(start..start + PLAIN.len()));
            for (code, alone) in all_values().zip(&read_alone) {
                let input = with(code);
                let range = start..start + code.len();
                let checked = check(entry, &input);
                let root = checked.root();
                let same = inside(&root, &range) == *alone && around(&root, &range) == whole;
                if !checked.diags.is_empty() || !same {
                    wrong.push(format!(
                        "{input:?}, same tree: {same}\n  {:?}",
                        checked.diags
                    ));
                }
            }
        }
    }
    wrong
}

#[test]
fn a_closed_hole_has_no_error_in_any_string_before_any_text() {
    let wrong = wrong_in(PLACES[0], &STRINGS);
    assert_none(&wrong, STRINGS.len() * BEHIND.len() * all_values().count());
}

#[test]
fn a_string_with_a_closed_hole_leaves_the_code_around_it_alone() {
    let strings = [STRINGS[0], STRINGS[4], STRINGS[6]];
    let wrong: Vec<String> = PLACES[1..]
        .iter()
        .flat_map(|&place| wrong_in(place, &strings))
        .collect();
    let all = strings.len() * BEHIND.len() * all_values().count() * (PLACES.len() - 1);
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_closed_holes_with_quotes_and_tags_in_strings() {
    assert_parse(
        "closed_holes_with_quotes_and_tags_in_strings",
        Entry::Body,
        concat!(
            "x = \"${if (gql\"k\" ?? b) \"$\" else <meta>} k\"\n",
            "x = css\"${<b name=\"n\"> <br></b>}\"\n",
            "x = \"\"\"\n  \"j\" ${\"k ${f(\"l\")}\"} ${c}\n  \"\"\"\n",
            "y = \"a\"\n",
        ),
        &[],
    );
}
