//! A number as a design token's value: `css_number = decimal_lit [ css_unit ]`, one token, whose unit
//! touches it (Language specification → Declarations → Other declarations). Its digits follow the
//! rules of any number (Lexical structure → Literals → Numbers): a `_` only between two of them, one
//! on both sides of the point, no zero before the first, and no unit after a hex or a binary one.

use laros_diagnostics::messages::S119;
use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Entry, assert_errors, assert_parse, at, check, diag};

/// Files with `§` for a token's value.
const PLACES: [&str; 6] = [
    "tokens {\n  space {\n    gap: §\n    next: 8px\n  }\n}\nnumber n = 1\n",
    "tokens {\n  space {\n    first: \"x\"\n    gap: §\n  }\n  color { ink: \"#111\" }\n}\n",
    "tokens { space { gap: §; next: 8px } }\n",
    "tokens { space { gap: §, next: 8px } }\n",
    "theme Dark { space { gap: § } }\nrecord R { string s }\n",
    "tokens {\n  space {\n    gap:\n      §\n    next: 8px\n  }\n}\n",
];

#[test]
fn a_number_written_as_code_writes_one_is_a_value_with_and_without_a_unit() {
    let mut wrong = Vec::new();
    let values = [
        "0", "10", "0.5rem", "5.0", "1_0px", "1_000", "1.5e3ms", "2e-1em", "0%",
    ];
    for place in PLACES {
        let simple = without_trivia(&check(Entry::File, &place.replace('§', "4px")).root());
        for value in values {
            let input = place.replace('§', value);
            let checked = check(Entry::File, &input);
            let meant: Vec<String> = simple
                .iter()
                .map(|line| line.replace("\"4px\"", &format!("{value:?}")))
                .collect();
            if !checked.diags.is_empty() || without_trivia(&checked.root()) != meant {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * values.len());
}

/// White space is a space or a tab, before the value and after it.
#[test]
fn a_tab_beside_a_tokens_value_is_no_part_of_it() {
    let mut wrong = Vec::new();
    for place in PLACES.iter().filter(|place| place.contains("gap: §")) {
        for value in ["8px", "1.5rem", "700", "\"x\""] {
            let with =
                |before: &str, after: &str| place.replace(" §", &format!("{before}{value}{after}"));
            let meant = check(Entry::File, &with(" ", ""));
            assert_eq!(meant.diags, [], "{value:?} in {place:?}");
            for (before, after) in [
                ("\t", ""),
                ("\t\t", ""),
                (" \t ", ""),
                ("", ""),
                ("\t", "\t"),
            ] {
                let input = with(before, after);
                let checked = check(Entry::File, &input);
                if !checked.diags.is_empty()
                    || without_trivia(&checked.root()) != without_trivia(&meant.root())
                {
                    wrong.push(format!("{input:?}\n  {:?}", checked.diags));
                }
            }
        }
    }
    assert_none(&wrong, 5 * 4 * 5);
}

/// Every form a value has, a text beside the numbers, with one entry on a line and two. The `e` of
/// `1em` is the unit's, since no digit follows it.
#[test]
fn the_tree_of_the_correct_values_of_tokens() {
    let input = concat!(
        "tokens {\n",
        "  size {\n",
        "    none: 0\n",
        "    whole: 700\n",
        "    decimal: 1.5\n",
        "    small: 0.25rem; half: 50%\n",
        "    split: 1_000px, both: 1_0.2_5vw\n",
        "    letter: 1em\n",
        "    power: 1.5e3ms\n",
        "    less: 2E-1s\n",
        "    more: 1e+2\n",
        "    shadow: \"0 1px 2px black\"\n",
        "  }\n",
        "}\n",
    );
    assert_parse("correct_values_of_tokens", Entry::File, input, &[]);
}

/// The number before a name ends at the comma. A `_` starts a name as a letter does (Lexical structure → Names),
/// and a comment or a line break can stand between a name and its `:` (Comments, rule 1).
#[test]
fn a_token_with_an_underscore_or_a_comment_at_its_name_is_one_like_any_other() {
    for place in [
        "tokens { color { §: 8px, a: 4px } }\n",
        "tokens { color { a: 4px, §: 8px } }\n",
        "tokens {\n  color {\n    §: 8px,\n    a: 4px\n  }\n}\n",
        "tokens {\n  color {\n    a: 4px,\n    §: 8px\n  }\n}\n",
    ] {
        let read = |name: &str| {
            let checked = assert_errors(Entry::File, &place.replace('§', name), &[]);
            assert_eq!(checked.count(SyntaxKind::TOKEN_ENTRY), 2, "{place:?}");
            without_trivia(&checked.root())
        };
        for name in ["_b", "b<!-- c -->", "b <!-- c\n --> ", "b\n"] {
            let tree: Vec<String> = read(name)
                .iter()
                .map(|line| line.replace("\"_b\"", "\"b\""))
                .collect();
            assert_eq!(tree, read("b"), "{name:?} in {place:?}");
        }
    }
}

/// A `,` with no name and `:` behind it is the value's own, so the one error is at all of it. A name ends the
/// value, also with a comment behind it, and so does the group's `}`.
#[test]
fn a_value_with_a_comma_of_its_own_is_one_error_up_to_the_next_name_or_the_groups_end() {
    for (input, entries) in [
        (
            "tokens { font { body: Inter, serif, line<!-- c -->: 1.5 } }\n",
            2,
        ),
        ("tokens { font { body: Inter, serif } }\n", 1),
    ] {
        let value = "Inter, serif";
        let error = diag(S119 {}, at(input, value, 0), value).not_safe("\"Inter, serif\"");
        let checked = assert_errors(Entry::File, input, &[error]);
        assert_eq!(checked.count(SyntaxKind::TOKEN_ENTRY), entries);
    }
}

/// A token's value is one line of CSS, so a string over several lines is none.
#[test]
fn a_string_over_several_lines_is_no_tokens_value_and_is_one_error() {
    let long = "\"\"\"\n      0 1px\n      2px black\n      \"\"\"";
    let input = format!("tokens {{\n  shadow {{\n    small: {long}\n    next: 8px\n  }}\n}}\n");
    let error = diag(S119 {}, at(&input, long, 0), long);
    let checked = assert_errors(Entry::File, &input, &[error]);
    assert_eq!(checked.count(SyntaxKind::TOKEN_ENTRY), 2);
}

/// A digit stands on both sides of the point, no zero before the first, and no space before the unit.
/// Quotes make a value of the first three, and no size of `4 px`.
#[test]
fn what_only_looks_like_a_tokens_number_is_one_error_over_the_value() {
    for (value, can_be_text) in [
        (".5rem", true),
        ("5.", true),
        ("007px", true),
        ("4 px", false),
    ] {
        let input = format!("tokens {{\n  size {{\n    gap: {value}\n    next: 8px\n  }}\n}}\n");
        let error = diag(S119 {}, at(&input, value, 0), value);
        let expected = if can_be_text {
            error.not_safe(&format!("\"{value}\""))
        } else {
            error
        };
        assert_errors(Entry::File, &input, &[expected]);
    }
}
