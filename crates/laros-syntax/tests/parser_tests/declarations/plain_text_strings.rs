//! The strings read before any code runs hold no `${}`: an import's path and an exported name
//! written as a string (Language specification → Modules → Imports, rules 2 and 6), and a test's
//! name (Declarations → Other declarations, rule 8).

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The one error of a string, at its first `${…}`, the `nth` `hole` of the input. `what` is the
/// string, like "an import's path", and `part` what it's the text of.
fn plain_text(input: &str, hole: &str, nth: usize, what: &str, part: &str) -> Diag {
    diag(
        Code::S160,
        at(input, hole, nth),
        hole,
        &format!("{what} is plain text, so it holds no `${{ … }}`"),
        &format!("Write {part} out in full: it's read before any code runs."),
    )
}

#[test]
fn an_import_path_with_a_hole_is_one_error() {
    let input = concat!(
        "import { a } from \"./${x}\"\n",
        "import { b } from \"./a${\"b\"}c/${d}\"\n",
        "import \"./${e}.css\"\n",
        "import * as g from \"${h}\"\n",
        "import { i } from \"./i\"\n",
        "function void f() { }\n",
    );
    let path = |hole| plain_text(input, hole, 0, "an import's path", "the path");
    assert_parse(
        "import_paths_with_holes",
        Entry::File,
        input,
        &[path("${x}"), path("${\"b\"}"), path("${e}"), path("${h}")],
    );
}

#[test]
fn an_exported_name_with_a_hole_is_one_error() {
    let input = concat!(
        "import { \"a${b}\" as c } from \"pkg\"\n",
        "import { \"aria-label\" as label, \"x${1}y${2}\" as z, d } from \"pkg\"\n",
        "function void f() { }\n",
    );
    let name = |hole| plain_text(input, hole, 0, "an exported name", "the name");
    assert_parse(
        "exported_names_with_holes",
        Entry::File,
        input,
        &[name("${b}"), name("${1}")],
    );
}

#[test]
fn a_tests_name_with_a_hole_is_one_error() {
    let input = concat!(
        "test \"adds ${n}\" { assert 1 == 1 }\n",
        "test \"a ${\"b\"} c ${d}\" { assert \"${e}\" == \"f\" }\n",
        "test \"adds one\" { assert 1 == 1 }\n",
    );
    let name = |hole| plain_text(input, hole, 0, "a test's name", "the name");
    assert_parse(
        "test_names_with_holes",
        Entry::File,
        input,
        &[name("${n}"), name("${\"b\"}")],
    );
}

/// A `$` or a brace that opens no hole is text like any other.
#[test]
fn a_dollar_sign_or_a_brace_in_one_of_them_is_text() {
    assert_parse(
        "plain_text_strings_with_dollar_signs",
        Entry::File,
        concat!(
            "import { a } from \"./\\${x}\"\n",
            "import { \"$b\" as b, \"c}\" as c, \"\\${d}\" as d } from \"$pkg\"\n",
            "test \"costs \\${n}, or $5 {a}\" { assert 1 == 1 }\n",
        ),
        &[],
    );
}

/// The string's own mistake stands first on its line. Where the hole is left open too, that it has no
/// place there is what's shown, and that it's open is recorded.
#[test]
fn one_left_open_is_one_error_and_what_stands_below_it_stays() {
    let input = concat!(
        "import { a } from \"./${b}\n",
        "import { c } from \"./${d\n",
        "test \"adds ${n} {\n",
        "  assert 1 == 1\n",
        "}\n",
        "function void f() { }\n",
    );
    let open_string = |nth| {
        diag(
            Code::S007,
            at(input, "\"", nth),
            "\"",
            "this string isn't closed before the end of its line",
            "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
        )
    };
    let checked = assert_parse(
        "plain_text_strings_left_open",
        Entry::File,
        input,
        &[
            open_string(0),
            diag(
                Code::S160,
                at(input, "${d", 0),
                "${d",
                "an import's path is plain text, so it holds no `${ … }`",
                "Write the path out in full: it's read before any code runs.",
            ),
            open_string(2),
        ],
    );
    let hole = at(input, "${d", 0).start;
    let open_hole = diag(
        Code::S046,
        hole..hole + 2,
        "${",
        "this `${` isn't closed on its line",
        "Put the expression on one line, or compute it into a constant first.",
    );
    assert!(checked.found.contains(&open_hole), "{:?}", checked.found);
}

/// To write a value in it, or anything else, would be the same mistake: the hole itself is the
/// error.
#[test]
fn an_empty_hole_is_the_same_error() {
    let input = "import { a } from \"./${}\"\ntest \"${}\" { assert 1 == 1 }\n";
    assert_parse(
        "plain_text_strings_with_empty_holes",
        Entry::File,
        input,
        &[
            plain_text(input, "${}", 0, "an import's path", "the path"),
            plain_text(input, "${}", 1, "a test's name", "the name"),
        ],
    );
}
