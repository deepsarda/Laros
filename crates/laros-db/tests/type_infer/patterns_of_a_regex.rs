//! The pattern and the flags of a `regex(…)` are written right there, so that the pattern can be checked when the app
//! is built (Language specification → Modules → The pattern passed to regex; API reference → 1.12).

use laros_db::placed_diagnostics;
use laros_diagnostics::messages::{S009, T015, T040};
use laros_diagnostics::{CommandKind, Message, NoSource};

use crate::make_db;
use crate::programs::{
    Around, Program, Says, assert_rows, does_not_fit, wrong_errors_of_the_checker,
};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
string letters = \"^[a-z]+$\"
function void show(string title, string search, boolean isOn, List<string> titles, string? maybe, number count,
  boolean? isMaybeOn) {
  ",
    after: "\n}\n",
};

fn no_pattern() -> Says {
    T015::PatternNotWritten {}.into()
}

fn no_flag(name: &'static str) -> Says {
    T015::FlagNotWritten { name }.into()
}

fn no_text(found: &'static str) -> Says {
    does_not_fit(found, "string").into()
}

#[test]
fn a_pattern_is_a_text_in_quotes_without_values() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "boolean isWord = title.includes(regex(\"^[a-z]+$\"))",
                &[
                    "title: string",
                    "\"^[a-z]+$\": string",
                    "regex(\"^[a-z]+$\"): Regex",
                    "title.includes(regex(\"^[a-z]+$\")): boolean",
                ],
            ),
            // Braces that the pattern looks for.
            (
                "Regex name = regex(\"\\\\$\\\\{name\\\\}\")",
                &[
                    "\"\\\\$\\\\{name\\\\}\": string",
                    "regex(\"\\\\$\\\\{name\\\\}\"): Regex",
                ],
            ),
            // To look for a text that's only known later, no pattern is needed.
            (
                "boolean isThere = title.includes(search)",
                &[
                    "title: string",
                    "search: string",
                    "title.includes(search): boolean",
                ],
            ),
            (
                "boolean isThere = title.includes(maybe ?? \"\")",
                &[
                    "title: string",
                    "maybe: string?",
                    "\"\": string",
                    "maybe ?? \"\": string",
                    "title.includes(maybe ?? \"\"): boolean",
                ],
            ),
        ],
        vec![
            (
                "boolean isThere = title.includes(regex(«search»))",
                vec![no_pattern()],
            ),
            (
                "boolean isThere = title.includes(regex(«\"^@{search}$\"»))",
                vec![no_pattern()],
            ),
            // Also where the text stands in the same file.
            (
                "boolean isWord = title.includes(regex(«letters»))",
                vec![no_pattern()],
            ),
            (
                "Regex start = regex(«if (isOn) \"^a\" else \"^b\"»)",
                vec![no_pattern()],
            ),
            (
                "List<string> found = titles.filter((string t) => t.includes(regex(«search», ignoreCase: true)))",
                vec![no_pattern()],
            ),
            // Another type would be no pattern either once it's converted, so that's no error of its own.
            ("Regex a = regex(«maybe»)", vec![no_pattern()]),
            ("Regex a = regex(«count»)", vec![no_pattern()]),
            // This one is written right here, and it's no text.
            ("Regex a = regex(«5»)", vec![no_text("number")]),
        ],
    );
}

#[test]
fn a_flag_is_true_or_false() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Regex a = regex(\"^a\", ignoreCase: true, multiline: false, dotAll: true)",
                &[
                    "\"^a\": string",
                    "true: boolean",
                    "false: boolean",
                    "true: boolean",
                    "regex(\"^a\", ignoreCase: true, multiline: false, dotAll: true): Regex",
                ],
            ),
            // Two patterns, and a choice between them.
            (
                "Regex a = if (isOn) regex(\"^a\", ignoreCase: true) else regex(\"^a\")",
                &[
                    "isOn: boolean",
                    "\"^a\": string",
                    "true: boolean",
                    "regex(\"^a\", ignoreCase: true): Regex",
                    "\"^a\": string",
                    "regex(\"^a\"): Regex",
                    "if (isOn) regex(\"^a\", ignoreCase: true) else regex(\"^a\"): Regex",
                ],
            ),
        ],
        vec![
            (
                "Regex a = regex(\"^a\", ignoreCase: «isOn»)",
                vec![no_flag("ignoreCase")],
            ),
            (
                "Regex a = regex(\"^a\", multiline: «!isOn»)",
                vec![no_flag("multiline")],
            ),
            (
                "Regex a = regex(\"^a\", ignoreCase: true, dotAll: «title == \"a\"»)",
                vec![no_flag("dotAll")],
            ),
            (
                "Regex a = regex(\"^a\", ignoreCase: «isMaybeOn»)",
                vec![no_flag("ignoreCase")],
            ),
            // The pattern is there, and the flag has no name.
            (
                "Regex a = regex(\"^a\", «isOn»)",
                vec![
                    T015::SeveralOptions {
                        callee: "regex",
                        names: "`ignoreCase:`, `multiline:` and `dotAll:`",
                    }
                    .into(),
                ],
            ),
            (
                "Regex a = regex(«search», ignoreCase: «isOn»)",
                vec![no_pattern(), no_flag("ignoreCase")],
            ),
        ],
    );
}

/// Each sentence once, with what it says of the pattern. A string writes each backslash twice, and so do they.
#[test]
fn a_mistake_in_a_pattern_is_named() {
    let nothing_closed = |sign| T040::PatternClosesNothing { sign }.into();
    let nothing_to_repeat = |sign| T040::PatternNothingToRepeat { sign }.into();
    let backwards = |range, turned| T040::PatternRangeBackwards { range, turned }.into();
    assert_rows(
        IN_SHOW,
        &[
            // The right pattern that looks most like each wrong one.
            (
                r#"List<Regex> all = [regex("^[a-z]"), regex("^(ab)+$"), regex(".*\\.png"), regex("a\\)")]"#,
                &[
                    r#""^[a-z]": string"#,
                    r#"regex("^[a-z]"): Regex"#,
                    r#""^(ab)+$": string"#,
                    r#"regex("^(ab)+$"): Regex"#,
                    r#"".*\\.png": string"#,
                    r#"regex(".*\\.png"): Regex"#,
                    r#""a\\)": string"#,
                    r#"regex("a\\)"): Regex"#,
                    r#"[regex("^[a-z]"), regex("^(ab)+$"), regex(".*\\.png"), regex("a\\)")]: List<Regex>"#,
                ],
            ),
            (
                r#"List<Regex> all = [regex("a@b"), regex("^[\\w.-]+@"), regex("[a-zA-Z]"), regex("[0-9]")]"#,
                &[
                    r#""a@b": string"#,
                    r#"regex("a@b"): Regex"#,
                    r#""^[\\w.-]+@": string"#,
                    r#"regex("^[\\w.-]+@"): Regex"#,
                    r#""[a-zA-Z]": string"#,
                    r#"regex("[a-zA-Z]"): Regex"#,
                    r#""[0-9]": string"#,
                    r#"regex("[0-9]"): Regex"#,
                    r#"[regex("a@b"), regex("^[\\w.-]+@"), regex("[a-zA-Z]"), regex("[0-9]")]: List<Regex>"#,
                ],
            ),
        ],
        vec![
            (
                r#"Regex a = regex(«"^[a-z"»)"#,
                vec![T040::PatternSetOpen {}.into()],
            ),
            (
                r#"Regex a = regex(«"^(ab+$"»)"#,
                vec![T040::PatternGroupOpen {}.into()],
            ),
            (r#"Regex a = regex(«"ab)"»)"#, vec![nothing_closed(")")]),
            (
                r#"Regex a = regex(«"*.png"»)"#,
                vec![nothing_to_repeat("*")],
            ),
            (
                r#"Regex a = regex(«"{name}"»)"#,
                vec![T040::PatternBrace {}.into()],
            ),
            (
                r#"Regex a = regex(«"a\\@b"»)"#,
                vec![T040::PatternBackslash { behind: "@" }.into()],
            ),
            (
                r#"Regex a = regex(«"^[\\w-.]+@"»)"#,
                vec![T040::PatternRangeWithSet { set: r"\\w" }.into()],
            ),
            (
                r#"Regex a = regex(«"[a-Z]"»)"#,
                vec![T040::PatternLetters { range: "a-Z" }.into()],
            ),
            (
                r#"Regex a = regex(«"[9-0]"»)"#,
                vec![backwards("9-0", "0-9")],
            ),
            (
                r#"Regex a = regex(«"[z-a]"»)"#,
                vec![backwards("z-a", "a-z")],
            ),
            (
                r#"Regex a = regex(«"[\\+-\\*]"»)"#,
                vec![backwards(r"\\+-\\*", r"\\*-\\+")],
            ),
            (
                r#"Regex a = regex(«"(?i)\\d+"»)"#,
                vec![T040::PatternUnreadable { rest: r"(?i)\\d+" }.into()],
            ),
        ],
    );
}

/// Wherever the pattern stands in the call, and however its text is written. One wrong pattern hides no other error.
#[test]
fn a_mistake_in_a_pattern_is_named_in_every_place() {
    let set_open = || T040::PatternSetOpen {}.into();
    let nothing_closed = || T040::PatternClosesNothing { sign: ")" }.into();
    assert_rows(
        IN_SHOW,
        &[(
            r#"boolean isWord = title.includes(regex(ignoreCase: true, pattern: "^[a-z]+$"))"#,
            &[
                "title: string",
                "true: boolean",
                r#""^[a-z]+$": string"#,
                r#"regex(ignoreCase: true, pattern: "^[a-z]+$"): Regex"#,
                r#"title.includes(regex(ignoreCase: true, pattern: "^[a-z]+$")): boolean"#,
            ],
        )],
        vec![
            (
                r#"boolean isWord = title.includes(regex(ignoreCase: true, pattern: «"^[a-z"»))"#,
                vec![set_open()],
            ),
            (
                "Regex a = regex(«\"\"\"\n    ^[a-z\n    \"\"\"»)",
                vec![set_open()],
            ),
            (
                r#"boolean isOne = title.includes(regex(«"^[a-z"»)) || title.includes(regex(«"ab)"»))"#,
                vec![set_open(), nothing_closed()],
            ),
            (
                r#"List<string> found = titles.filter((string t) => t.includes(regex(«"ab)"»)))"#,
                vec![nothing_closed()],
            ),
            (
                r#"Regex a = regex(«"^[a-z"», ignoreCase: «isOn»)"#,
                vec![set_open(), no_flag("ignoreCase")],
            ),
        ],
    );
    let constant = Around {
        path: "lib/a.lr",
        item: "letters",
        before: "",
        after: "\n",
    };
    assert_rows(
        constant,
        &[(
            r#"Regex letters = regex("^[a-z]+$")"#,
            &[r#""^[a-z]+$": string"#, r#"regex("^[a-z]+$"): Regex"#],
        )],
        vec![(r#"Regex letters = regex(«"^[a-z"»)"#, vec![set_open()])],
    );
}

/// The text keeps a backslash that a string should have twice, so the pattern is the one that was meant, and the only
/// error is about the backslash.
#[test]
fn a_right_pattern_with_single_backslashes_has_no_second_error() {
    for (pattern, letter) in [(r"^\(a$", "("), (r"a\)", ")"), (r"^\d{4}$", "d")] {
        let source = format!(
            "function boolean fits(string title) {{\n  return title.includes(regex(\"{pattern}\"))\n}}\n"
        );
        let db = make_db(&[("lib/a.lr", &source)]);
        let front_end = placed_diagnostics(&db, CommandKind::Check);
        let found = front_end
            .iter()
            .map(|e| (e.code, e.message.to_string(), e.fix.to_string()));
        let escape = format!("\\{letter}");
        let escape: Message = S009::NoSuchEscape {
            found: &escape,
            letter,
        }
        .into();
        let (text, help) = (escape.text(&NoSource), escape.help(&NoSource));
        let expected = (escape.code(), text.to_string(), help.to_string());
        assert_eq!(found.collect::<Vec<_>>(), [expected], "{pattern}");
        let program = Program {
            path: "lib/a.lr",
            item: "fits",
            source: &source,
            beside: &[],
        };
        assert_eq!(wrong_errors_of_the_checker(program, &[]), None, "{pattern}");
    }
}
