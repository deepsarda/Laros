//! `||` and `&&` as JavaScript has them, where they give one of their sides: `||` for a value in place of `null`,
//! and `&&` for a tag that's there only sometimes. In Laros both take booleans and give one.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::T011;

use crate::programs::{Around, Says, assert_rows};

fn or_for_null(found: &str) -> Vec<Says> {
    vec![T011::OrForNull { found }.into()]
}

fn no_boolean(op: &str, found: &str) -> Vec<Says> {
    let found = Arg::Ty(found.into());
    vec![T011::LogicNotBool { op, found }.into()]
}

#[test]
fn a_value_in_place_of_null_stands_behind_two_question_marks() {
    const IN_SHOW: Around = Around {
        path: "lib/a.lr",
        item: "show",
        before: "\
function string titled(string title) { return title }
function void show(string? name, number? count, boolean open, boolean wide) {
  ",
        after: "\n}\n",
    };
    assert_rows(
        IN_SHOW,
        &[
            (
                "string shown = name ?? \"nobody\"",
                &[
                    "name: string?",
                    "\"nobody\": string",
                    "name ?? \"nobody\": string",
                ],
            ),
            (
                "boolean either = open || wide",
                &["open: boolean", "wide: boolean", "open || wide: boolean"],
            ),
            (
                "if (name != null || open) {}",
                &[
                    "name: string?",
                    "null: string?",
                    "name != null: boolean",
                    "open: boolean",
                    "name != null || open: boolean",
                ],
            ),
        ],
        vec![
            (
                "string shown = «name» || \"nobody\"",
                or_for_null("string?"),
            ),
            ("number shown = «count» || 0", or_for_null("number?")),
            (
                "string shown = titled(«name» || \"nobody\")",
                or_for_null("string?"),
            ),
            (
                "string shown = \"Hi, @{«name» || \"nobody\"}\"",
                or_for_null("string?"),
            ),
            // Here it asks whether there's a name, and `??` wouldn't help.
            ("if («name» || open) {}", no_boolean("||", "string?")),
            ("if (open || «name») {}", no_boolean("||", "string?")),
        ],
    );
}

#[test]
fn a_tag_that_is_there_only_sometimes_stands_in_an_if() {
    const IN_SHOW: Around = Around {
        path: "ui/show.component.lr",
        item: "Show",
        before: "\
component Card() { <b>Card</b> }
component Show(boolean open, boolean wide, string? title, number count) {
  <div>",
        after: "</div>\n}\n",
    };
    let and_for_if = || vec![T011::AndForIf {}.into()];
    assert_rows(
        IN_SHOW,
        &[
            ("@if (open) { <p>Hello</p> }", &["open: boolean"]),
            (
                "@if (open && wide) { <p>Hello</p> }",
                &["open: boolean", "wide: boolean", "open && wide: boolean"],
            ),
            (
                "@if (title != null) { <p>@{title}</p> }",
                &[
                    "title: string?",
                    "null: string?",
                    "title != null: boolean",
                    "title: string",
                ],
            ),
            (
                "<button disabled=@{open && wide}>Save</button>",
                &["open: boolean", "wide: boolean", "open && wide: boolean"],
            ),
        ],
        vec![
            ("@{open && «<p>Hello</p>»}", and_for_if()),
            ("@{title && «<p>Hello</p>»}", and_for_if()),
            ("@{title != null && «<p>@{title}</p>»}", and_for_if()),
            ("@{count > 0 && «<Card />»}", and_for_if()),
            ("@{open && wide && «<Card />»}", and_for_if()),
        ],
    );
}
