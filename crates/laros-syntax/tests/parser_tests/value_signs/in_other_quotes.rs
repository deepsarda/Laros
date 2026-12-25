//! A value in a string whose quotes are another language's. "In backticks a `${name}` can only be the value",
//! so the fix of the quotes writes the right sign. "In single quotes it can be the value or text", so the fix
//! changes only the quotes, "and the `${` has rule 2's error, as between double quotes" (Language
//! specification → Lexical structure → Literals → Strings).

use laros_diagnostics::Code;

use super::Sentence;
use crate::recovery::mistakes;
use crate::{Diag, Entry, at, check, diag};

/// `string` as a variable's value, with a line below that has to stay as it is.
fn with(string: &str) -> String {
    format!("a = {string}\nb = \"c\"\n")
}

/// What the quotes of `written` are called.
fn called(written: &str) -> &'static str {
    if written.starts_with('`') {
        "backticks"
    } else {
        "single ones"
    }
}

/// The error of the quotes of `written` in `input`, whose edit writes `laros` over the string.
fn quotes(input: &str, written: &str, laros: &str) -> Diag {
    let called = called(written);
    diag(
        Code::S006,
        at(input, written, 0),
        written,
        &format!("strings use double quotes, and {written} uses {called}"),
        &format!("Write {laros}. laros fix writes it."),
    )
    .safe(laros)
}

/// The error of each `${` in `input`.
fn signs(input: &str) -> Vec<Diag> {
    let starts = input.match_indices("${").map(|(at, _)| at);
    starts.map(|start| Sentence::DollarSign.at(start)).collect()
}

#[test]
fn a_value_in_backticks_is_one_error_whose_edit_writes_the_right_sign() {
    for (written, laros) in [
        ("`Hello ${name}`", "\"Hello @{name}\""),
        ("`${name}`", "\"@{name}\""),
        ("`${a} and ${b.c}`", "\"@{a} and @{b.c}\""),
        ("`${f(a)}${b + 1}`", "\"@{f(a)}@{b + 1}\""),
        // Signs that are text stay as they are.
        ("`$${price}`", "\"$@{price}\""),
        ("`me@${host}`", "\"me@@{host}\""),
        ("`$5 {a} ${b}`", "\"$5 {a} @{b}\""),
        ("`it's \"${a}\"`", "\"it's \\\"@{a}\\\"\""),
    ] {
        let input = with(written);
        let found = mistakes(&check(Entry::Body, &input));
        assert_eq!(found, [quotes(&input, written, laros)]);
        assert_eq!(check(Entry::Body, &with(laros)).diags, [], "{laros:?}");
    }
}

#[test]
fn a_dollar_and_braces_in_single_quotes_keep_their_sign_and_are_asked_about() {
    for (written, laros, value, text) in [
        (
            "'Hello ${name}'",
            "\"Hello ${name}\"",
            "\"Hello @{name}\"",
            "\"Hello $\\{name\\}\"",
        ),
        ("'${name}'", "\"${name}\"", "\"@{name}\"", "\"$\\{name\\}\""),
        (
            "'${a} and ${b.c}'",
            "\"${a} and ${b.c}\"",
            "\"@{a} and @{b.c}\"",
            "\"$\\{a\\} and $\\{b.c\\}\"",
        ),
        (
            "'$${price}, @{a}'",
            "\"$${price}, @{a}\"",
            "\"$@{price}, @{a}\"",
            "\"$$\\{price\\}, @{a}\"",
        ),
        (
            "'it\\'s \"${name}\"'",
            "\"it's \\\"${name}\\\"\"",
            "\"it's \\\"@{name}\\\"\"",
            "\"it's \\\"$\\{name\\}\\\"\"",
        ),
    ] {
        let input = with(written);
        let mut expected = signs(&input);
        expected.insert(0, quotes(&input, written, laros));
        assert_eq!(mistakes(&check(Entry::Body, &input)), expected);
        // Once the quotes are right, the signs are all that's left, and nobody asks about either meaning.
        let double = with(laros);
        let left = mistakes(&check(Entry::Body, &double));
        assert_eq!(left, signs(&double));
        for meant in [value, text] {
            assert_eq!(check(Entry::Body, &with(meant)).diags, [], "{meant:?}");
        }
    }
}

/// "An `@{name}` is the value in whatever quotes."
#[test]
fn a_value_with_the_right_sign_has_only_the_error_of_its_quotes() {
    for (written, laros) in [
        ("'Hello @{name}'", "\"Hello @{name}\""),
        ("`Hello @{name}`", "\"Hello @{name}\""),
        ("'@{a}@{b.c}'", "\"@{a}@{b.c}\""),
        ("'$@{price}'", "\"$@{price}\""),
        ("`${a} @{b}`", "\"@{a} @{b}\""),
        // No value stands in these.
        ("'costs $5'", "\"costs $5\""),
        ("'a$'", "\"a$\""),
        ("'$ {a}'", "\"$ {a}\""),
        ("'{a}'", "\"{a}\""),
    ] {
        let input = with(written);
        let found = mistakes(&check(Entry::Body, &input));
        assert_eq!(found, [quotes(&input, written, laros)]);
        assert_eq!(check(Entry::Body, &with(laros)).diags, [], "{laros:?}");
    }
}

/// These have no edit, and their advice is to write the whole string again. So nothing asks about a sign in
/// it.
#[test]
fn a_string_that_is_left_open_or_written_again_by_hand_has_no_error_of_its_sign() {
    const CLOSE_IT: &str = "Write it between double quotes, closed where the string ends.";
    const CLOSE_IT_OR_LINES: &str = "Write it between double quotes, closed where the string ends, or between `\"\"\"` if its text has several lines.";
    const ESCAPES: &str = "Write it between double quotes, and check its escapes: there, only \\\\, \\\", \\@, \\{, \\}, \\n, \\r, \\t, \\0 and \\u{…} are escapes.";
    const CODE: &str = "Write it between double quotes, and the code in it as Laros code, in @{…}.";
    for (written, code, fix) in [
        ("'Hello ${name}", Code::S043, CLOSE_IT),
        ("'${name} and ${b", Code::S043, CLOSE_IT),
        ("`Hello ${name}", Code::S043, CLOSE_IT_OR_LINES),
        ("'\\1 ${name}'", Code::S044, ESCAPES),
        ("'${name} \\xZ'", Code::S044, ESCAPES),
        ("`\\1 ${name}`", Code::S044, ESCAPES),
        ("'a ${f(\"b\")} ${c}'", Code::S045, CODE),
        ("`a ${f(\"b\")} ${c}`", Code::S045, CODE),
        ("`a ${`b`} ${c}`", Code::S045, CODE),
    ] {
        let input = with(written);
        let called = called(written);
        let expected = diag(
            code,
            at(&input, written, 0),
            written,
            &format!("strings use double quotes, and {written} uses {called}"),
            fix,
        );
        assert_eq!(mistakes(&check(Entry::Body, &input)), [expected]);
    }
}
