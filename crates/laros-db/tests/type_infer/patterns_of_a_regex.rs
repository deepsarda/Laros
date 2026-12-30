//! The pattern and the flags of a `regex(…)` are written right there, so that the pattern can be checked when the app
//! is built (Language specification → Modules → The pattern passed to regex; API reference → 1.12).

use laros_diagnostics::messages::{T010, T015};

use crate::programs::{Around, Says, assert_rows};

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
    T010::Mismatch {
        found,
        expected: "string",
    }
    .into()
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
            // Of another type, or where it may be `null`, it has the error about that alone.
            ("Regex a = regex(«maybe»)", vec![no_text("string?")]),
            ("Regex a = regex(«count»)", vec![no_text("number")]),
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
                vec![
                    T010::Mismatch {
                        found: "boolean?",
                        expected: "boolean",
                    }
                    .into(),
                ],
            ),
            // The pattern is there, and the flag has no name.
            (
                "Regex a = regex(\"^a\", «isOn»)",
                vec![
                    T015::OptionByPosition {
                        name: "ignoreCase",
                        callee: "regex",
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
