//! A design token's value on the line below its `:`. "`DesignToken = identifier ":" ( string_lit |
//! css_number )`" (Language specification → Declarations → Other declarations), and "a line break
//! after any other token" than the ones a statement can end with "continues the statement" (Lexical
//! structure → Statements and line breaks, rule 1). A `:` is none of those. So a value reads the
//! same below it as beside it, a number with its unit too. With another entry there, the value is
//! missing.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Every form a token's value has.
const VALUES: [&str; 10] = [
    "4px",
    "1.5rem",
    "700",
    "50%",
    "0",
    "1_000px",
    "200ms",
    "\"#111\"",
    "\"0 1px 2px black\"",
    "\"a: b\"",
];

/// What may stand between the `:` and its value.
const BREAKS: [&str; 6] = [
    "\n",
    "\n      ",
    "\r\n      ",
    "\n\n\n      ",
    " <!-- a: 1px -->\n      ",
    "\n      <!-- a: 1px -->\n      ",
];

/// Texts with `§` for a `:` and a value.
const PLACES: [&str; 7] = [
    "tokens {\n  space {\n    list§\n  }\n}\nnumber n = 1\n",
    "tokens {\n  space {\n    list§\n    next: 8px\n    last: \"b\"\n  }\n  color { ink: \"#111\" }\n}\n",
    "tokens {\n  space {\n    first: 8px\n    list§\n  }\n}\n",
    "tokens { space { list§ } }\n",
    "tokens { space { list§; next: 8px } }\n",
    "theme Dark {\n  space {\n    list§\n    next: 8px\n  }\n}\n",
    "tokens { space { list§\n    next§\n  }\n}\n",
];

#[test]
fn a_tokens_value_below_its_colon_reads_as_the_one_beside_it() {
    let mut wrong = Vec::new();
    for text in PLACES {
        for value in VALUES {
            let with = |between: &str| text.replace('§', &format!(":{between}{value}"));
            let beside = check(Entry::File, &with(" "));
            assert_eq!(beside.diags, [], "{value:?} in {text:?}");
            for between in BREAKS {
                let input = with(between);
                let below = check(Entry::File, &input);
                if !below.diags.is_empty() {
                    wrong.push(format!("{input:?}\n  {:?}", below.diags));
                } else if without_trivia(&below.root()) != without_trivia(&beside.root()) {
                    wrong.push(format!("{input:?}\n  another tree"));
                }
            }
        }
    }
    assert_none(&wrong, PLACES.len() * VALUES.len() * BREAKS.len());
}

/// Any other CSS is no value, on the line below the `:` as beside it: "a string, whose text is the
/// CSS value, or a number with or without a CSS unit" (Other declarations, rule 5). The advice has
/// its quotes.
#[test]
fn other_css_below_a_tokens_colon_is_one_error_that_writes_it_as_a_string() {
    let mut wrong = Vec::new();
    let values = ["red", "#1a1a1a", "rgb(0, 0, 0)", "4px 8px", "-4px"];
    for text in PLACES
        .into_iter()
        .filter(|text| text.matches('§').count() == 1)
    {
        for value in values {
            for between in BREAKS {
                let written = format!(":{between}{value}");
                let quoted = format!("\"{value}\"");
                let followed = format!(":{between}{quoted}");
                let slip = Slip {
                    written: &written,
                    shown: &quoted,
                    followed: &followed,
                };
                wrong.extend(misleads((Entry::File, text), slip, |start| {
                    let at = start + ":".len() + between.len();
                    diag(
                        Code::S119,
                        at..at + value.len(),
                        value,
                        &format!(
                            "`{value}` isn't a token's value, which is a string, or a number with \
                             or without a CSS unit"
                        ),
                        &format!("Write `{quoted}`."),
                    )
                }));
            }
        }
    }
    let all = (PLACES.len() - 1) * values.len() * BREAKS.len();
    assert_none(&wrong, all);
}

/// The error at `found`, which starts at `start`, where a value goes.
fn no_value(start: usize, found: &str) -> Diag {
    diag(
        Code::S020,
        start..start + found.len(),
        found,
        &format!("expected a design token value, found `{found}`"),
        "Add a design token value here.",
    )
}

/// What ends the entry, or starts another item, is no value, so one is missing, and each of them
/// stays what it is.
#[test]
fn what_starts_or_ends_another_item_below_a_tokens_colon_is_no_value() {
    for (found, input, entries, groups) in [
        (
            "next",
            "tokens {\n  space {\n    list:\n    next: 4px\n  }\n}\n",
            2,
            1,
        ),
        (
            "next",
            "tokens {\n  space {\n    list: <!-- a -->\n    next:\n      4px\n  }\n}\n",
            2,
            1,
        ),
        (
            "}",
            "tokens {\n  space {\n    list:\n  }\n  more { a: 4px }\n}\n",
            2,
            2,
        ),
    ] {
        let checked = check(Entry::File, input);
        let start = at(input, found, 0).start;
        assert_eq!(checked.diags, [no_value(start, found)], "{input:?}");
        let counts = [SyntaxKind::TOKEN_ENTRY, SyntaxKind::TOKEN_GROUP].map(|k| checked.count(k));
        assert_eq!(counts, [entries, groups], "{input:?}");
    }
}

/// Both of the braces above it are still open, which is an error for each.
#[test]
fn a_declaration_below_a_tokens_colon_is_no_value_and_stays_a_declaration() {
    let input = "tokens {\n  space {\n    list:\nrecord R { string s }\nnumber n = 1\n";
    let never_closed = |nth| {
        diag(
            Code::S021,
            at(input, "{", nth),
            "{",
            "this `{` is never closed",
            "Close it with `}`.",
        )
    };
    let checked = check(Entry::File, input);
    let record = at(input, "record", 0).start;
    assert_eq!(
        checked.diags,
        [never_closed(0), never_closed(1), no_value(record, "record")]
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1);
}

#[test]
fn the_tree_of_tokens_with_their_values_below_them_and_of_one_with_none() {
    let input = concat!(
        "tokens {\n",
        "  space {\n",
        "    list:\n",
        "      4px\n",
        "    wide: <!-- a note -->\n",
        "      \"2rem\"\n",
        "    none:\n",
        "    next: 8px\n",
        "  }\n",
        "}\n",
    );
    let checked = assert_parse(
        "token_values_on_the_line_below",
        Entry::File,
        input,
        &[no_value(at(input, "next", 0).start, "next")],
    );
    assert_eq!(checked.count(SyntaxKind::TOKEN_ENTRY), 4);
}
