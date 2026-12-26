//! A number as a design token's value: `css_number = decimal_lit [ css_unit ]`, one token, whose unit
//! touches it (Language specification → Declarations → Other declarations). Its digits follow the
//! rules of any number (Lexical structure → Literals → Numbers): a `_` only between two of them, one
//! on both sides of the point, no zero before the first, and no unit after a hex or a binary one.
//! Each number written wrong is one error over the value, which writes it right.

use laros_diagnostics::{
    Message,
    messages::{S010, S012, S119},
};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Entry, assert_parse, at, check, diag, one_error_on};

/// Files with `§` for a token's value.
const PLACES: [&str; 6] = [
    "tokens {\n  space {\n    gap: §\n    next: 8px\n  }\n}\nnumber n = 1\n",
    "tokens {\n  space {\n    first: \"x\"\n    gap: §\n  }\n  color { ink: \"#111\" }\n}\n",
    "tokens { space { gap: §; next: 8px } }\n",
    "tokens { space { gap: §, next: 8px } }\n",
    "theme Dark { space { gap: § } }\nrecord R { string s }\n",
    "tokens {\n  space {\n    gap:\n      §\n    next: 8px\n  }\n}\n",
];

/// A tab in the value is named by its code point, as in any message.
fn no_value(written: &str, right: &str) -> Message {
    let found = written.replace('\t', "U+0009");
    S119 {
        found: &*found,
        right,
    }
    .into()
}

/// Each is one error in each place, over the value, and its entry and the ones around it stay.
#[test]
fn a_number_written_wrong_is_one_error_over_the_value() {
    let no_digit_in_front = |found| S012::NoDigitInFront { found }.into();
    let no_digit_after = |digits| S012::NoDigitAfter { digits }.into();
    let values: [(&str, &str, Message); 16] = [
        (".5rem", "0.5rem", no_digit_in_front(".5rem")),
        (".25%", "0.25%", no_digit_in_front(".25%")),
        ("5.", "5.0", no_digit_after("5")),
        ("5.px", "5.0px", no_digit_after("5")),
        ("1__0px", "1_0px", S010::Underscore {}.into()),
        ("1_px", "1px", S010::Underscore {}.into()),
        // "A number with no prefix has no leading zeros."
        ("007px", "7px", no_value("007px", "7px")),
        ("00.5em", "0.5em", no_value("00.5em", "0.5em")),
        // `css_number` has a `decimal_lit`, so CSS never sees a number of code in another base.
        ("0x1F", "31", no_value("0x1F", "31")),
        ("0o17", "15", no_value("0o17", "15")),
        ("4 px", "4px", no_value("4 px", "4px")),
        ("4\tpx", "4px", no_value("4\tpx", "4px")),
        ("50 %", "50%", no_value("50 %", "50%")),
        // What follows these is CSS of its own, so nothing joins them.
        ("0 auto", "\"0 auto\"", no_value("0 auto", "\"0 auto\"")),
        ("1 solid", "\"1 solid\"", no_value("1 solid", "\"1 solid\"")),
        ("4 8", "\"4 8\"", no_value("4 8", "\"4 8\"")),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, right, message) in &values {
            wrong.extend(differs((Entry::File, place), written, right, |start| {
                diag(message.clone(), start..start + written.len(), written)
            }));
            let input = place.replace('§', written);
            let root = check(Entry::File, &input).root();
            let values = root.descendants_with_tokens().filter(|part| {
                let is_value = part.kind() == SyntaxKind::DESIGN_TOKEN_VALUE;
                is_value && part.to_string() == *written
            });
            assert_eq!(values.count(), 1, "{input:?}");
        }
    }
    assert_none(&wrong, PLACES.len() * values.len());
}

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

/// `Fields(X) = [ X { ( "," | end ) X } [ "," | ";" ] ]`: a `,`, a `;` or a line's end stands between
/// two entries. With none of them, the value ends where the next entry starts, so it's the `,` that's
/// missing, not a value of `4px b: 8px`.
#[test]
fn two_tokens_on_one_line_with_nothing_between_them_are_one_error_behind_the_first() {
    let mut wrong = Vec::new();
    let files = [
        "tokens { space { a: 4px § } }\n",
        "tokens {\n  space {\n    a: 4px §\n    next: 8px\n  }\n  color { ink: \"#111\" }\n}\n",
        "tokens { space { a: 4px\t§; next: 8px } }\n",
        "theme Dark { space { a: 0.5 §, next: 8px } }\nrecord R { string s }\n",
        "tokens { space { a: \"x\" § } }\n",
    ];
    for file in files {
        for second in ["b: 8px", "b: \"y\"", "b_1: 1.5rem"] {
            wrong.extend(differs((Entry::File, file), second, "", |start| {
                let line = file[..start].matches('\n').count() + 1;
                one_error_on(line, Entry::File, &file.replace('§', second))
            }));
        }
    }
    assert_none(&wrong, files.len() * 3);
    for between in ["; ", ", ", "\n", ";", ","] {
        let input = format!("tokens {{ space {{ a: 4px{between}b: 8px }} }}\n");
        let checked = check(Entry::File, &input);
        assert_eq!(checked.diags, [], "{input:?}");
        assert_eq!(checked.count(SyntaxKind::TOKEN_ENTRY), 2, "{input:?}");
    }
}

#[test]
fn the_trees_of_numbers_in_design_tokens() {
    let input = concat!(
        "tokens {\n",
        "  space {\n",
        "    sm:\t8px\t\n",
        "    md: .5rem\n",
        "    lg: 5.\n",
        "    xl: 1__0px\n",
        "    m: 1; no: 007px, n: 2\n",
        "    hex: 0x1F\n",
        "    gap: 4 rem\n",
        "    ok: 1_0px\n",
        "  }\n",
        "}\n",
    );
    let error = |message: Message, written: &str| diag(message, at(input, written, 0), written);
    let no_value = |written, right| error(no_value(written, right), written);
    let checked = assert_parse(
        "design_tokens_with_numbers",
        Entry::File,
        input,
        &[
            error(S012::NoDigitInFront { found: ".5rem" }.into(), ".5rem"),
            error(S012::NoDigitAfter { digits: "5" }.into(), "5."),
            error(S010::Underscore {}.into(), "1__0px"),
            no_value("007px", "7px"),
            no_value("0x1F", "31"),
            no_value("4 rem", "4rem"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::TOKEN_ENTRY), 10);
}
