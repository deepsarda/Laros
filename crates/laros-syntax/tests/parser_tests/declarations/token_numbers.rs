//! A number as a design token's value: `css_number = decimal_lit [ css_unit ]`, one token, whose unit
//! touches it (Language specification → Declarations → Other declarations). Its digits follow the
//! rules of any number (Lexical structure → Literals → Numbers): a `_` only between two of them, one
//! on both sides of the point, no zero before the first, and no unit after a hex or a binary one.

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Entry, check};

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
