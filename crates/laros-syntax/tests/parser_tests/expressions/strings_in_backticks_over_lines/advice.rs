//! What else to change once `"""` stand for the backticks: the code in a `${…}`, an escape that Laros
//! has no such meaning for, and a `"""` in the text. Each is said only where the string has one.

use super::{over_lines, wrong_in};
use crate::around::assert_none;
use crate::{Entry, check};

const HOLES: &str = " Write the code in each ${…} as Laros code, on one line.";
const ESCAPES: &str =
    " Check its escapes: there, only \\\\, \\\", \\$, \\n, \\r, \\t, \\0 and \\u{…} are escapes.";
const TRIPLE_QUOTES: &str = " Write a `\"\"\"` in the text as `\\\"\"\"`.";

const PLACE: (Entry, &str) = (Entry::File, "string a = §\nstring b = \"x\"\n");

/// Asserts that a string over several lines with each of `pieces` in it, on its first line, between
/// two others and on its last, has the advice that goes on with `also`.
#[track_caller]
fn assert_adds(also: &str, pieces: &[&str]) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for piece in pieces {
        for string in [
            format!("`one {piece} b\n  two`"),
            format!("`\n  {piece}\n`"),
            format!("`one\r\n  {piece} b\r\n  two`"),
            format!("`one\n  two {piece} b`"),
        ] {
            all += 1;
            wrong.extend(wrong_in(PLACE, &string, also));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn a_string_that_reads_the_same_between_triple_quotes_needs_no_more_advice() {
    assert_adds(
        "",
        &[
            "${id}",
            "${user.name}${count + 1} ${f(a, b)} ${items[0]}",
            // A `$` with no `{` right after it is text, and `\$` is one in Laros too.
            "$5 $ {a} $",
            "\\${id}",
            "\\${'a'}",
            // Every escape that Laros has.
            "\\\\ \\\" \\$ \\n \\r \\t \\0 \\u{1F600} \\u{a}",
            // One or two quotes end no `"""` string.
            "\"one\" \"\" two",
            // The first `"` of three is escaped already.
            "\\\"\"\"",
        ],
    );
}

#[test]
fn code_in_a_hole_that_isnt_laros_code_on_one_line_is_named() {
    assert_adds(
        HOLES,
        &[
            "${f(\n    id)}",
            "${\n    id\n  }",
            "${'a'}",
            "${ok ? `a` : `b`}",
            "${items.map((i) => `<li>${i}</li>`)}",
            "${items.map((i) => `\n    <li>${i}</li>\n  `)}",
            // No code at all is a mistake in Laros.
            "${}",
            // What's wrong in the code is no matter of the text around it.
            "${'\\x41'}",
            "${f('\"\"\"')}",
        ],
    );
}

/// One left open ends at its line, so the backtick on a line below still closes the string.
#[test]
fn a_hole_left_open_above_the_last_line_is_named() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for string in [
        "`one ${id\n  two`",
        "`one ${f(id\n  two`",
        "`one\n  two ${id\n  three\n`",
        "`one ${id\r\n  two`",
    ] {
        all += 1;
        wrong.extend(wrong_in(PLACE, string, HOLES));
    }
    assert_none(&wrong, all);
}

#[test]
fn an_escape_that_laros_doesnt_have_is_named() {
    assert_adds(
        ESCAPES,
        &[
            "\\x41",
            "\\u0041",
            "don\\'t",
            "\\`a\\`",
            "\\v",
            // JavaScript leaves out the line break behind a `\`.
            "a \\\n",
            // An old octal escape, and not a null and a `1`.
            "\\01",
            // "The number must be a Unicode scalar value" of "1 to 6 hex digits".
            "\\u{D800}",
            "\\u{110000}",
            "\\u{0000041}",
            "\\u{}",
        ],
    );
}

#[test]
fn three_quotes_in_the_text_are_named() {
    assert_adds(TRIPLE_QUOTES, &["\"\"\"", "a\"\"\"\"b", "\"\"\"a\"\"\""]);
}

/// Each sentence stands by itself or beside the others, always in this order.
#[test]
fn what_else_to_change_is_said_once_each_and_in_one_order() {
    let causes = [
        ("${'a'}", HOLES),
        ("\\x41", ESCAPES),
        ("\"\"\"", TRIPLE_QUOTES),
    ];
    let mut wrong = Vec::new();
    for chosen in 0..1 << causes.len() {
        let is_chosen = |nth: usize| chosen & (1 << nth) != 0;
        let of = |part: fn(&(&'static str, &'static str)) -> &'static str| -> Vec<&str> {
            let nths = (0..causes.len()).filter(|&nth| is_chosen(nth));
            nths.map(|nth| part(&causes[nth])).collect()
        };
        let (mut pieces, also) = (of(|cause| cause.0), of(|cause| cause.1).concat());
        for _ in 0..2 {
            // Each one twice, on two lines.
            let string = format!("`{0}\n  {0}`", pieces.join(" b "));
            wrong.extend(wrong_in(PLACE, &string, &also));
            pieces.reverse();
        }
    }
    assert_none(&wrong, 2 << causes.len());
}

/// "What the advice writes has to compile" (Language specification → Declarations → The order of
/// parts): once all of it is followed, nothing is wrong.
#[test]
fn a_string_written_as_the_advice_says_has_no_error() {
    for (string, also, followed) in [
        (
            "`one ${id}\n  two`",
            "",
            "\"\"\"\n  one ${id}\n  two\n  \"\"\"",
        ),
        ("`\n  one\n  two\n`", "", "\"\"\"\n  one\n  two\n  \"\"\""),
        (
            "`${ok ? `a` : `b`}\n  ${f(\n    id)}`",
            HOLES,
            "\"\"\"\n  ${if (ok) \"a\" else \"b\"}\n  ${f(id)}\n  \"\"\"",
        ),
        (
            "`\\x41 don\\'t\n  \\`two\\``",
            ESCAPES,
            "\"\"\"\n  \\u{41} don't\n  `two`\n  \"\"\"",
        ),
        (
            "`one \"\"\"\n  two`",
            TRIPLE_QUOTES,
            "\"\"\"\n  one \\\"\"\"\n  two\n  \"\"\"",
        ),
    ] {
        let (entry, text) = PLACE;
        let start = text.find('§').expect("a place for the string");
        let found = check(entry, &text.replace('§', string)).diags;
        assert_eq!(found, [over_lines(start, string, also)]);
        assert_eq!(
            check(entry, &text.replace('§', followed)).diags,
            [],
            "{followed}"
        );
    }
}
