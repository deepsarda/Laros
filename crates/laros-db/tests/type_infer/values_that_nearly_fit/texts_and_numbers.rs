//! A text for a number, a number for a text, and a case written as a text.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T011};

use super::far_off;
use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name; number age }
union Plan = Free | Pro
function number double(number n) { return n * 2 }
function string shout(string s) { return s }
function Plan chosen(Plan p) { return p }
function void show(number n, string text, boolean done, Plan plan) {
  ",
    after: "\n}\n",
};

fn says(message: impl Into<Message>) -> Vec<Says> {
    vec![Says::Sentence(message.into())]
}

fn text_for_number() -> Vec<Says> {
    says(T010::TextForNumber {})
}

fn number_for_text() -> Vec<Says> {
    says(T010::NumberForText {})
}

#[test]
fn a_text_becomes_a_number_with_parse_and_a_number_a_text_in_quotes() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "number age = number.parse(text) ?? 0",
                &[
                    "number: no type",
                    "text: string",
                    "number.parse(text): number?",
                    "0: number",
                    "number.parse(text) ?? 0: number",
                ],
            ),
            (
                "string age = shout(\"@{n}\")",
                &["n: number", "\"@{n}\": string", "shout(\"@{n}\"): string"],
            ),
            (
                "boolean same = n == 5",
                &["n: number", "5: number", "n == 5: boolean"],
            ),
        ],
        vec![
            ("number age = «\"5\"»", text_for_number()),
            ("number age = «text.trim()»", text_for_number()),
            ("mut number age = 0\nage = «text»", text_for_number()),
            ("number age = double(«\"5\"»)", text_for_number()),
            (
                "User user = User { name: \"Asha\", age: «\"5\"» }",
                text_for_number(),
            ),
            ("List<number> all = [1, «\"2\"»]", text_for_number()),
            ("boolean same = n == «\"5\"»", text_for_number()),
            ("boolean other = n != «\"5\"»", text_for_number()),
            ("boolean same = n == «text»", text_for_number()),
            ("string age = «5»", number_for_text()),
            ("mut string age = \"\"\nage = «n»", number_for_text()),
            ("string age = shout(«n»)", number_for_text()),
            ("User user = User { name: «5», age: 5 }", number_for_text()),
            ("List<string> all = [\"a\", «2»]", number_for_text()),
            ("boolean same = text == «5»", number_for_text()),
            // The help is true for a type with a `?` too.
            ("number? age = «\"5\"»", text_for_number()),
            ("string? age = «5»", number_for_text()),
            // Neither help makes a `boolean`, or a text of one.
            ("boolean ready = «\"true\"»", far_off("string", "boolean")),
            ("string ready = «done»", far_off("boolean", "string")),
        ],
    );
}

/// Two texts are compared by their letters, so `"10" < "5"`. Which of a text and a number comes first is asked for the
/// number in the text, and so the text is what has to change.
#[test]
fn a_text_is_read_as_a_number_before_it_is_more_or_less_than_one() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "boolean less = text < \"5\"",
                &["text: string", "\"5\": string", "text < \"5\": boolean"],
            ),
            (
                "boolean less = text.length < 5",
                &[
                    "text: string",
                    "text.length: number",
                    "5: number",
                    "text.length < 5: boolean",
                ],
            ),
            (
                "boolean less = (number.parse(text) ?? 0) < 5",
                &[
                    "number: no type",
                    "text: string",
                    "number.parse(text): number?",
                    "0: number",
                    "number.parse(text) ?? 0: number",
                    "5: number",
                    "(number.parse(text) ?? 0) < 5: boolean",
                ],
            ),
        ],
        vec![
            ("boolean less = «text» < 5", text_for_number()),
            ("boolean less = «text» <= 5", text_for_number()),
            ("boolean more = «text» > 5", text_for_number()),
            ("boolean more = «text» >= 5", text_for_number()),
            ("boolean more = 5 < «text»", text_for_number()),
            ("boolean less = 5 >= «text»", text_for_number()),
            ("boolean less = «text» < n", text_for_number()),
            ("boolean less = n < «\"5\"»", text_for_number()),
            ("boolean less = «\"@{n}\"» < 5", text_for_number()),
            // Whether they're the same is asked of two texts as well as of two numbers.
            ("boolean other = «5» != text", number_for_text()),
        ],
    );
}

#[test]
fn a_function_returns_a_text_or_a_number_as_its_type_says() {
    let around = |before| Around {
        path: "lib/a.lr",
        item: "show",
        before,
        after: "\n}\n",
    };
    assert_rows(
        around("function number show(string text) {\n  "),
        &[],
        vec![
            ("return «text»", text_for_number()),
            ("return text.length", vec![]),
        ],
    );
    assert_rows(
        around("function string show(number n) {\n  "),
        &[],
        vec![
            ("return «n»", number_for_text()),
            ("return \"@{n}\"", vec![]),
        ],
    );
}

/// As in TypeScript, where `"Free" | "Pro"` is a type.
#[test]
fn a_case_stands_without_quotes() {
    let case_as_text = || {
        let (case, r#union) = ("Free", "Plan");
        says(T010::CaseAsText { case, r#union })
    };
    assert_rows(
        IN_SHOW,
        &[
            (
                "Plan picked = chosen(Free)",
                &["Free: Plan", "chosen(Free): Plan"],
            ),
            (
                "boolean free = plan == Free",
                &["plan: Plan", "Free: Plan", "plan == Free: boolean"],
            ),
        ],
        vec![
            ("Plan picked = «\"Free\"»", case_as_text()),
            ("Plan picked = chosen(«\"Free\"»)", case_as_text()),
            ("boolean free = plan == «\"Free\"»", case_as_text()),
            ("boolean paid = plan != «\"Free\"»", case_as_text()),
            (
                "number seats = match (plan) { «\"Free\"» => 1; _ => 2 }",
                case_as_text(),
            ),
            // No case is called that.
            ("Plan picked = «\"free\"»", far_off("string", "Plan")),
            (
                "boolean free = «plan == \"free\"»",
                says(T011::Comparison {
                    op: "==",
                    left: "Plan",
                    right: "string",
                }),
            ),
            ("Plan picked = «text»", far_off("string", "Plan")),
        ],
    );
}
