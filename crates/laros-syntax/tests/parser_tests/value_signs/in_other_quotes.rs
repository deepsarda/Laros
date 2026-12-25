//! A value in a string whose quotes are another language's. "In backticks a `${name}` can only be the value",
//! so the fix of the quotes writes the right sign. "In single quotes it can be the value or text", so the fix
//! changes only the quotes, "and the `${` has rule 2's error, as between double quotes" (Language
//! specification → Lexical structure → Literals → Strings).

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S006, S043, S044, S045},
};

use super::Sentence;
use crate::recovery::mistakes;
use crate::{Diag, Entry, at, check, diag};

/// `string` as a variable's value, with a line below that has to stay as it is.
fn with(string: &str) -> String {
    format!("a = {string}\nb = \"c\"\n")
}

/// What the quotes of `written` are called.
fn called(written: &str) -> Arg {
    if written.starts_with('`') {
        Arg::from(NoteId::Backticks)
    } else {
        Arg::from(NoteId::SingleQuotes)
    }
}

/// The error of the quotes of `written` in `input`, whose edit writes `laros` over the string.
fn quotes(input: &str, written: &str, laros: &str) -> Diag {
    let called = called(written);
    diag(
        S006 {
            found: written,
            words: called,
            right: laros,
        },
        at(input, written, 0),
        written,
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
    let assert_one = |written: &str, says: Message| {
        let input = with(written);
        let expected = diag(says, at(&input, written, 0), written);
        assert_eq!(mistakes(&check(Entry::Body, &input)), [expected]);
    };
    for (found, or) in [
        ("'Hello ${name}", Arg::from("")),
        ("'${name} and ${b", Arg::from("")),
        ("`Hello ${name}", NoteId::OrBetweenTripleQuotes.into()),
    ] {
        let words = called(found);
        assert_one(found, S043 { found, words, or }.into());
    }
    for found in ["'\\1 ${name}'", "'${name} \\xZ'", "`\\1 ${name}`"] {
        let words = called(found);
        assert_one(found, S044 { found, words }.into());
    }
    for found in [
        "'a ${f(\"b\")} ${c}'",
        "`a ${f(\"b\")} ${c}`",
        "`a ${`b`} ${c}`",
    ] {
        let words = called(found);
        assert_one(found, S045 { found, words }.into());
    }
}
