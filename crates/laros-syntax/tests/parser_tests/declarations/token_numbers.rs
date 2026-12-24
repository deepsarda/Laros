//! A number as a design token's value: `css_number = decimal_lit [ css_unit ]`, one token, whose unit
//! touches it (Language specification → Declarations → Other declarations). Its digits follow the
//! rules of any number (Lexical structure → Literals → Numbers): a `_` only between two of them, one
//! on both sides of the point, no zero before the first, and no unit after a hex or a binary one.
//! Each number written wrong is one error over the value, which writes it right.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Entry, assert_parse, at, check, diag};

/// Files with `§` for a token's value.
const PLACES: [&str; 6] = [
    "tokens {\n  space {\n    gap: §\n    next: 8px\n  }\n}\nnumber n = 1\n",
    "tokens {\n  space {\n    first: \"x\"\n    gap: §\n  }\n  color { ink: \"#111\" }\n}\n",
    "tokens { space { gap: §; next: 8px } }\n",
    "tokens { space { gap: §, next: 8px } }\n",
    "theme Dark { space { gap: § } }\nrecord R { string s }\n",
    "tokens {\n  space {\n    gap:\n      §\n    next: 8px\n  }\n}\n",
];

/// Asserts that each of `values`, which is written wrong, is one error in each place, over the value,
/// with the text that `says` gives for it, and that its entry and the ones around it stay. The second
/// of each two is what the error writes.
#[track_caller]
fn assert_written_right(code: Code, says: impl Fn(&str) -> String, values: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, right) in values {
            wrong.extend(differs((Entry::File, place), written, right, |start| {
                diag(
                    code,
                    start..start + written.len(),
                    written,
                    &says(written),
                    &format!("Write `{right}`."),
                )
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

/// A tab in the value is named by its code point, as in any message.
fn no_value(written: &str) -> String {
    let written = written.replace('\t', "U+0009");
    format!(
        "`{written}` isn't a token's value, which is a string, or a number with or without a CSS \
         unit"
    )
}

/// "Write `0.5`, not `.5`."
#[test]
fn a_number_with_no_digit_before_its_point_is_one_error_that_writes_the_zero() {
    assert_written_right(
        Code::S012,
        |written| format!("`{written}` needs a digit before its decimal point"),
        &[
            (".5rem", "0.5rem"),
            (".5", "0.5"),
            (".25%", "0.25%"),
            (".05em", "0.05em"),
        ],
    );
}

/// "Write `0.5`, not … `5.`."
#[test]
fn a_number_with_no_digit_after_its_point_is_one_error_that_writes_the_zero() {
    assert_written_right(
        Code::S054,
        |written| format!("`{written}` needs a digit after its decimal point"),
        &[("5.", "5.0"), ("5.px", "5.0px"), ("50.%", "50.0%")],
    );
}

/// "`_` may only sit between two digits."
#[test]
fn a_number_with_an_underscore_out_of_place_is_one_error_that_writes_it_between_two_digits() {
    assert_written_right(
        Code::S011,
        |written| format!("`{written}` has a `_` that isn't between two digits"),
        &[
            ("1__0px", "1_0px"),
            ("1___000", "1_000"),
            ("1_px", "1px"),
            ("1.5__0em", "1.5_0em"),
        ],
    );
}

/// "A number with no prefix has no leading zeros."
#[test]
fn a_number_with_a_zero_before_its_first_digit_is_one_error_that_leaves_it_out() {
    assert_written_right(
        Code::S119,
        no_value,
        &[("007px", "7px"), ("010", "10"), ("00.5em", "0.5em")],
    );
}

/// `css_number` has a `decimal_lit`, so CSS never sees a number of code in another base.
#[test]
fn a_hex_a_binary_and_an_octal_number_are_one_error_that_writes_the_decimal_one() {
    assert_written_right(
        Code::S119,
        no_value,
        &[
            ("0x1F", "31"),
            ("0xff", "255"),
            ("0b10", "2"),
            ("0o17", "15"),
        ],
    );
}

#[test]
fn a_unit_apart_from_its_number_is_one_error_that_joins_them_whatever_the_unit() {
    assert_written_right(
        Code::S119,
        no_value,
        &[
            ("4 px", "4px"),
            ("4\tpx", "4px"),
            ("1.5 rem", "1.5rem"),
            ("2   em", "2em"),
            ("50 %", "50%"),
            ("200 ms", "200ms"),
            ("1 fr", "1fr"),
            ("90 deg", "90deg"),
            ("100 vh", "100vh"),
        ],
    );
}

/// What follows the number is CSS of its own, so nothing joins them.
#[test]
fn a_number_with_a_word_that_is_no_unit_after_it_is_one_error_that_writes_a_string() {
    assert_written_right(
        Code::S119,
        no_value,
        &[
            ("0 auto", "\"0 auto\""),
            ("1 solid", "\"1 solid\""),
            ("4 8", "\"4 8\""),
        ],
    );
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
fn two_tokens_on_one_line_with_nothing_between_them_are_one_error_at_the_second() {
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
            let (name, _) = second.split_once(':').expect("a name");
            wrong.extend(differs((Entry::File, file), second, "", |start| {
                diag(
                    Code::S020,
                    start..start + name.len(),
                    name,
                    &format!("expected `,` or `}}`, found `{name}`"),
                    "Add `,` or `}` here.",
                )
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
        "    lg: 5.; xl: 1__0px, no: 007px\n",
        "    hex: 0x1F\n",
        "    gap: 4 rem\n",
        "    ok: 1_0px\n",
        "  }\n",
        "}\n",
    );
    let error = |code, written: &str, text: &str, right: &str| {
        let fix = format!("Write `{right}`.");
        diag(code, at(input, written, 0), written, text, &fix)
    };
    let checked = assert_parse(
        "design_tokens_with_numbers",
        Entry::File,
        input,
        &[
            error(
                Code::S012,
                ".5rem",
                "`.5rem` needs a digit before its decimal point",
                "0.5rem",
            ),
            error(
                Code::S054,
                "5.",
                "`5.` needs a digit after its decimal point",
                "5.0",
            ),
            error(
                Code::S011,
                "1__0px",
                "`1__0px` has a `_` that isn't between two digits",
                "1_0px",
            ),
            error(Code::S119, "007px", &no_value("007px"), "7px"),
            error(Code::S119, "0x1F", &no_value("0x1F"), "31"),
            error(Code::S119, "4 rem", &no_value("4 rem"), "4rem"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::TOKEN_ENTRY), 8);
}
