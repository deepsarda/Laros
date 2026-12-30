//! A date or a time that's written as a text: read when the app is built, and wrong where there's no such day or time
//! (Language specification → Lexical structure → A string literal as another type's literal).

use laros_diagnostics::Code;
use laros_diagnostics::messages::{T010, T040};

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Task { string title; PlainDate due }
function void remind(PlainDate day) {}
function void show(string input, string? maybe, string month, PlainDate day) {
  ",
    after: "\n}\n",
};

fn unreadable(ty: &'static str, text: &'static str) -> Vec<Says> {
    let example = match ty {
        "Instant" => "2026-10-03T04:00:00Z",
        "PlainDate" => "2026-10-03",
        "PlainDateTime" => "2026-10-03T09:30",
        "PlainTime" => "09:30",
        _ => "2026-10-03T09:30+05:30[Asia/Kolkata]",
    };
    let r#type = ty;
    vec![
        T040::Unreadable {
            text,
            r#type,
            example,
        }
        .into(),
    ]
}

fn no_month(month: &'static str) -> Vec<Says> {
    vec![T040::Month { month }.into()]
}

fn no_day(date: &'static str, days: u32) -> Vec<Says> {
    vec![T040::Day { date, days }.into()]
}

fn no_time(time: &'static str) -> Vec<Says> {
    vec![T040::Time { time }.into()]
}

fn is_a_string(expected: &'static str) -> Vec<Says> {
    let found = "string";
    vec![T010::StringForText { found, expected }.into()]
}

#[test]
fn a_date_is_a_day_that_exists() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "PlainDate due = \"2026-10-03\"",
                &["\"2026-10-03\": PlainDate"],
            ),
            (
                "PlainDate due = \"2026-01-31\"",
                &["\"2026-01-31\": PlainDate"],
            ),
            (
                "PlainDate due = \"2026-12-31\"",
                &["\"2026-12-31\": PlainDate"],
            ),
            (
                "PlainDate due = \"2026-04-30\"",
                &["\"2026-04-30\": PlainDate"],
            ),
            // A leap year: every fourth, but only every fourth of the years that begin a century.
            (
                "PlainDate due = \"2028-02-29\"",
                &["\"2028-02-29\": PlainDate"],
            ),
            (
                "PlainDate due = \"2000-02-29\"",
                &["\"2000-02-29\": PlainDate"],
            ),
            // Where a `string` is expected, it's any text.
            ("string text = \"2026-13-40\"", &["\"2026-13-40\": string"]),
        ],
        vec![
            ("PlainDate due = «\"2026-13-40\"»", no_month("13")),
            ("PlainDate due = «\"2026-00-10\"»", no_month("00")),
            // The day in front of the month.
            ("PlainDate due = «\"2026-31-10\"»", no_month("31")),
            ("PlainDate due = «\"2026-02-31\"»", no_day("2026-02-31", 28)),
            ("PlainDate due = «\"2026-02-29\"»", no_day("2026-02-29", 28)),
            ("PlainDate due = «\"2028-02-30\"»", no_day("2028-02-30", 29)),
            ("PlainDate due = «\"2100-02-29\"»", no_day("2100-02-29", 28)),
            ("PlainDate due = «\"2026-04-31\"»", no_day("2026-04-31", 30)),
            ("PlainDate due = «\"2026-12-32\"»", no_day("2026-12-32", 31)),
            ("PlainDate due = «\"2026-04-00\"»", no_day("2026-04-00", 30)),
        ],
    );
}

#[test]
fn a_time_is_one_that_a_clock_shows() {
    assert_rows(
        IN_SHOW,
        &[
            ("PlainTime opens = \"09:30\"", &["\"09:30\": PlainTime"]),
            ("PlainTime opens = \"00:00\"", &["\"00:00\": PlainTime"]),
            (
                "PlainTime closes = \"23:59:59\"",
                &["\"23:59:59\": PlainTime"],
            ),
            (
                "PlainTime exact = \"09:30:15.250\"",
                &["\"09:30:15.250\": PlainTime"],
            ),
        ],
        vec![
            ("PlainTime closes = «\"24:00\"»", no_time("24:00")),
            ("PlainTime opens = «\"09:60\"»", no_time("09:60")),
            ("PlainTime opens = «\"09:30:60\"»", no_time("09:30:60")),
            // The fraction isn't what's wrong.
            ("PlainTime opens = «\"09:75:15.250\"»", no_time("09:75:15")),
        ],
    );
}

#[test]
fn a_date_with_a_time_has_both_read() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "PlainDateTime starts = \"2026-10-03T09:30\"",
                &["\"2026-10-03T09:30\": PlainDateTime"],
            ),
            (
                "Instant sent = \"2026-10-03T04:00:00Z\"",
                &["\"2026-10-03T04:00:00Z\": Instant"],
            ),
            (
                "ZonedDateTime meeting = \"2026-03-28T09:00+00:00[Europe/London]\"",
                &["\"2026-03-28T09:00+00:00[Europe/London]\": ZonedDateTime"],
            ),
        ],
        vec![
            (
                "PlainDateTime starts = «\"2026-13-03T09:30\"»",
                no_month("13"),
            ),
            (
                "PlainDateTime starts = «\"2026-06-31T09:30\"»",
                no_day("2026-06-31", 30),
            ),
            (
                "PlainDateTime starts = «\"2026-10-03T24:00\"»",
                no_time("24:00"),
            ),
            (
                "Instant sent = «\"2026-02-29T04:00:00Z\"»",
                no_day("2026-02-29", 28),
            ),
            (
                "Instant sent = «\"2026-10-03T04:61:00Z\"»",
                no_time("04:61:00"),
            ),
            (
                "ZonedDateTime meeting = «\"2026-03-32T09:00+00:00[Europe/London]\"»",
                no_day("2026-03-32", 31),
            ),
            (
                "ZonedDateTime meeting = «\"2026-03-28T25:00+00:00[Europe/London]\"»",
                no_time("25:00"),
            ),
        ],
    );
}

/// Each type has "the one text form", so another way to write a date is an error that shows this one.
#[test]
fn a_text_in_another_form_is_told_the_one_that_goes_there() {
    let rows = [
        ("PlainDate", "3/10/2026"),
        ("PlainDate", "2026-1-5"),
        ("PlainDate", "2026-10-03T09:30"),
        ("PlainDate", "tomorrow"),
        ("PlainTime", "9:30"),
        ("PlainTime", "9:30 pm"),
        ("PlainDateTime", "2026-10-03 09:30"),
        ("PlainDateTime", "2026-10-03"),
        // A moment needs to know from where on the earth its time is.
        ("Instant", "2026-10-03T04:00:00"),
        ("ZonedDateTime", "2026-10-03T09:30+05:30"),
        // Characters of several bytes, next to where the text is cut in pieces.
        ("PlainDate", "２026-10-3"),
        ("PlainTime", "09:3０"),
        ("Instant", "2026-10-03T04:00+é5:30"),
    ];
    let sources = rows.map(|(ty, text)| format!("{ty} at = «\"{text}\"»"));
    let rows = sources.iter().zip(rows);
    let alike = rows.map(|(source, (ty, text))| (source.as_str(), unreadable(ty, text)));
    assert_rows(IN_SHOW, &[], alike.collect());
}

/// A text is read wherever something says that a date goes there, not only behind a declaration's `=`.
#[test]
fn a_date_is_read_in_every_place_that_expects_one() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "remind(\"2026-10-03\")",
                &["\"2026-10-03\": PlainDate", "remind(\"2026-10-03\"): void"],
            ),
            (
                "Task task = Task { title: \"Taxes\", due: \"2026-10-03\" }",
                &[
                    "\"Taxes\": string",
                    "\"2026-10-03\": PlainDate",
                    "Task { title: \"Taxes\", due: \"2026-10-03\" }: Task",
                ],
            ),
        ],
        vec![
            ("PlainDate? due = «\"2026-13-01\"»", no_month("13")),
            ("remind(«\"2026-13-01\"»)", no_month("13")),
            (
                "Task task = Task { title: \"Taxes\", due: «\"2026-13-01\"» }",
                no_month("13"),
            ),
            (
                "List<PlainDate> days = [\"2026-10-03\", «\"2026-13-01\"»]",
                no_month("13"),
            ),
            (
                "PlainDate due = PlainDate.parse(input) ?? «\"2026-13-01\"»",
                no_month("13"),
            ),
            (
                "PlainDate due = if (input == \"\") «\"2026-13-01\"» else \"2026-10-03\"",
                no_month("13"),
            ),
            // Of what `==` compares, the text is read as the other side.
            ("boolean isNow = day == «\"2026-13-01\"»", no_month("13")),
            // The type's name around it, for where nothing says which type is expected.
            ("log.info(\"due\", on: PlainDate(\"2026-10-03\"))", vec![]),
            (
                "log.info(\"due\", on: PlainDate(«\"2026-13-01\"»))",
                no_month("13"),
            ),
        ],
    );
}

#[test]
fn the_default_of_a_parameter_is_read_too() {
    let of_a_parameter = Around {
        path: "lib/a.lr",
        item: "label",
        before: "function string label(",
        after: ") { return day.text }\n",
    };
    assert_rows(
        of_a_parameter,
        &[(
            "PlainDate day = \"2026-10-03\"",
            &["day: PlainDate", "day.text: string"],
        )],
        vec![("PlainDate day = «\"2026-02-30\"»", no_day("2026-02-30", 28))],
    );
}

#[test]
fn a_date_in_an_attribute_is_read_too() {
    let in_a_tag = Around {
        path: "ui/days.component.lr",
        item: "Days",
        before: "\
component Day(PlainDate date, PlainDate? until = null) { <p>@{date.text}</p> }
component Days(string input) {
  ",
        after: "\n}\n",
    };
    assert_rows(
        in_a_tag,
        &[
            ("<Day date=\"2026-10-03\" />", &[]),
            ("<Day date=\"2026-10-03\" until=\"2026-10-04\" />", &[]),
        ],
        vec![
            ("<Day «date»=\"2026-13-03\" />", no_month("13")),
            ("<Day «date»=\"soon\" />", unreadable("PlainDate", "soon")),
            (
                "<Day date=\"2026-10-03\" «until»=\"2026-10-32\" />",
                no_day("2026-10-32", 31),
            ),
            ("<Day date=@{«input»} />", is_a_string("PlainDate")),
        ],
    );
}

/// "Only a literal is read this way." What's typed while the app runs goes through `parse`.
#[test]
fn a_string_is_no_date_and_is_told_to_go_through_parse() {
    assert_rows(
        IN_SHOW,
        &[
            // What the errors below say to write.
            (
                "PlainDate? due = PlainDate.parse(input)",
                &[
                    "PlainDate: no type",
                    "input: string",
                    "PlainDate.parse(input): PlainDate?",
                ],
            ),
            (
                "PlainTime? opens = PlainTime.parse(input)",
                &[
                    "PlainTime: no type",
                    "input: string",
                    "PlainTime.parse(input): PlainTime?",
                ],
            ),
            (
                "PlainDate? due = PlainDate.parse(\"2026-@{month}-01\")",
                &[
                    "PlainDate: no type",
                    "month: string",
                    "\"2026-@{month}-01\": string",
                    "PlainDate.parse(\"2026-@{month}-01\"): PlainDate?",
                ],
            ),
        ],
        vec![
            ("PlainDate due = «input»", is_a_string("PlainDate")),
            ("PlainDate? due = «input»", is_a_string("PlainDate")),
            ("PlainTime opens = «input»", is_a_string("PlainTime")),
            ("Instant sent = «input»", is_a_string("Instant")),
            ("Url home = «input»", is_a_string("Url")),
            ("remind(«input»)", is_a_string("PlainDate")),
            // "No other typed literal takes `@{}`" than a `Url` and a `Link`.
            (
                "PlainDate due = «\"2026-@{month}-01\"»",
                is_a_string("PlainDate"),
            ),
            ("PlainDate due = «maybe»", vec![Says::Something(Code::T010)]),
            // A form's empty field is no date either.
            ("PlainDate due = «\"\"»", vec![Says::Something(Code::T040)]),
        ],
    );
}
