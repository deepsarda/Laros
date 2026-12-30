//! "Where nothing says which type is expected, write the type's name around the literal": `PlainDate("2026-10-03")`
//! (Language specification → Lexical structure → A string literal as another type's literal, rule 2). Which texts are
//! a date or a time is in `dates_and_times_as_text`.

use laros_diagnostics::messages::{T010, T040};

use crate::programs::{
    Around, Program, Says, assert_no_row_is_wrong, assert_rows, types_of_all_expressions,
};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "function void show(string input) {\n  ",
    after: "\n}\n",
};

fn mismatch(expected: &str, found: &str) -> Vec<Says> {
    vec![T010::Mismatch { found, expected }.into()]
}

fn is_a_string(expected: &'static str) -> Vec<Says> {
    let found = "string";
    vec![T010::StringForText { found, expected }.into()]
}

#[test]
fn a_text_with_a_types_name_around_it_is_a_value_of_that_type() {
    let texts = [
        ("Duration", "30s"),
        ("Instant", "2026-10-03T04:00:00Z"),
        ("Link", "/orders"),
        ("Percent", "40pct"),
        ("PlainDate", "2026-10-03"),
        ("PlainDateTime", "2026-10-03T09:30"),
        ("PlainTime", "09:30"),
        ("Size", "10MB"),
        ("TimeZone", "Asia/Kolkata"),
        ("Url", "https://example.com"),
        ("ZonedDateTime", "2026-10-03T09:30+05:30[Asia/Kolkata]"),
    ];
    let mut wrong = Vec::new();
    for (ty, text) in texts {
        let call = format!("{ty}(\"{text}\")");
        let source = format!("function void show() {{\n  log.info(\"at\", at: {call})\n}}\n");
        let program = Program {
            path: "lib/a.lr",
            item: "show",
            source: &source,
            beside: &[],
        };
        let types = types_of_all_expressions(program);
        let expected = [format!("\"{text}\": {ty}"), format!("{call}: {ty}")];
        if !types
            .as_ref()
            .is_ok_and(|found| found.iter().filter(|it| expected.contains(it)).count() == 2)
        {
            wrong.push(format!("{call}\n  has {types:#?}"));
        }
    }
    assert_no_row_is_wrong(texts.len(), &wrong);
}

#[test]
fn what_it_gives_is_checked_like_every_value_of_the_type() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "number year = PlainDate(\"2026-10-03\").year",
                &[
                    "\"2026-10-03\": PlainDate",
                    "PlainDate(\"2026-10-03\"): PlainDate",
                    "PlainDate(\"2026-10-03\").year: number",
                ],
            ),
            // An address may have values in it.
            (
                "string host = Url(\"https://example.com/@{input}\").host",
                &[
                    "input: string",
                    "\"https://example.com/@{input}\": Url",
                    "Url(\"https://example.com/@{input}\"): Url",
                    "Url(\"https://example.com/@{input}\").host: string",
                ],
            ),
            (
                "string shown = Link(\"/orders/@{input}\").text",
                &[
                    "input: string",
                    "\"/orders/@{input}\": Link",
                    "Link(\"/orders/@{input}\"): Link",
                    "Link(\"/orders/@{input}\").text: string",
                ],
            ),
        ],
        vec![
            (
                "string day = «PlainDate(\"2026-10-03\")»",
                mismatch("string", "PlainDate"),
            ),
            (
                "string site = «Url(\"https://example.com\")»",
                mismatch("string", "Url"),
            ),
            ("Url home = «Link(\"/orders\")»", mismatch("Url", "Link")),
        ],
    );
}

#[test]
fn a_mistake_in_the_text_is_the_only_error() {
    let no_month = || vec![T040::Month { month: "13" }.into()];
    assert_rows(
        IN_SHOW,
        &[],
        vec![
            ("PlainDate due = PlainDate(«\"2026-13-40\"»)", no_month()),
            ("number year = PlainDate(«\"2026-13-40\"»).year", no_month()),
            // A `string` that was typed in goes through `parse`.
            (
                "number year = PlainDate(«input»).year",
                is_a_string("PlainDate"),
            ),
            ("string host = Url(«input»).host", is_a_string("Url")),
            (
                "string shown = Link(«input»).text",
                vec![T010::StringForLink { found: "string" }.into()],
            ),
        ],
    );
}

/// "In tests only: `Password(\"hunter2\")`" (API reference → 4.2).
#[test]
fn a_test_makes_a_password_from_a_text() {
    let in_a_test = Around {
        path: "lib/a.test.lr",
        item: "show",
        before: "function void show() {\n  ",
        after: "\n}\n",
    };
    assert_rows(
        in_a_test,
        &[(
            "number long = Password(\"hunter2\").length",
            &[
                "\"hunter2\": string",
                "Password(\"hunter2\"): Password",
                "Password(\"hunter2\").length: number",
            ],
        )],
        vec![(
            "string typed = «Password(\"hunter2\")»",
            mismatch("string", "Password"),
        )],
    );
}
