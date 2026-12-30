//! A length of time, a size, a share, a role and a time zone that's written as a text: read when the app is built, and
//! wrong where it's no such value (Language specification → Lexical structure → A string literal as another type's
//! literal).

use laros_diagnostics::messages::{T010, T040};

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
function void pause(Duration d) {}
function void show(string input, Instant sent) {
  ",
    after: "\n}\n",
};

/// A helper in the file of a test, where roles are written.
const IN_A_TEST: Around = Around {
    path: "lib/a.test.lr",
    item: "look",
    before: "\
function void look(Screen s, string name, AriaRole role) {
  ",
    after: "\n}\ntest \"a page\" { log.info(\"seen\") }\n",
};

fn unreadable(ty: &'static str, text: &'static str) -> Vec<Says> {
    let example = match ty {
        "Duration" => "30s",
        "Size" => "5MB",
        "Percent" => "40pct",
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

fn no_role(name: &'static str) -> Vec<Says> {
    vec![T040::NoRole { name }.into()]
}

fn near_role(name: &'static str, near: &'static str) -> Vec<Says> {
    vec![T040::NearRole { name, near }.into()]
}

fn no_zone(name: &'static str) -> Vec<Says> {
    vec![T040::NoZone { name }.into()]
}

fn near_zone(name: &'static str, near: &'static str) -> Vec<Says> {
    vec![T040::NearZone { name, near }.into()]
}

#[test]
fn a_number_with_a_unit_in_quotes_is_written_as_without_them() {
    assert_rows(
        IN_SHOW,
        &[
            ("Duration wait = \"30s\"", &["\"30s\": Duration"]),
            ("Duration wait = \"1_500ms\"", &["\"1_500ms\": Duration"]),
            ("Duration wait = \"1.5h\"", &["\"1.5h\": Duration"]),
            ("Duration week = \"7d\"", &["\"7d\": Duration"]),
            ("Size largest = \"5MB\"", &["\"5MB\": Size"]),
            ("Size smallest = \"512B\"", &["\"512B\": Size"]),
            ("Percent off = \"40pct\"", &["\"40pct\": Percent"]),
            ("Percent off = \"12.5pct\"", &["\"12.5pct\": Percent"]),
            (
                "pause(\"5m\")",
                &["\"5m\": Duration", "pause(\"5m\"): void"],
            ),
            // Where a `string` is expected, it's any text.
            ("string text = \"30 s\"", &["\"30 s\": string"]),
        ],
        vec![
            ("Duration wait = «\"30 s\"»", unreadable("Duration", "30 s")),
            (
                "Duration wait = «\"30 seconds\"»",
                unreadable("Duration", "30 seconds"),
            ),
            ("Duration wait = «\"30\"»", unreadable("Duration", "30")),
            ("Duration wait = «\"5min\"»", unreadable("Duration", "5min")),
            (
                "Duration wait = «\"1h30m\"»",
                unreadable("Duration", "1h30m"),
            ),
            ("Duration wait = «\"-5s\"»", unreadable("Duration", "-5s")),
            ("Duration wait = «\".5s\"»", unreadable("Duration", ".5s")),
            // An empty text is shown with its quotes.
            ("Duration wait = «\"\"»", unreadable("Duration", "\"\"")),
            ("Size largest = «\"5mb\"»", unreadable("Size", "5mb")),
            ("Size largest = «\"5 MB\"»", unreadable("Size", "5 MB")),
            ("Percent off = «\"40%\"»", unreadable("Percent", "40%")),
            // A value of another unit.
            ("Duration wait = «\"5MB\"»", unreadable("Duration", "5MB")),
            ("Size largest = «\"30s\"»", unreadable("Size", "30s")),
            ("Percent off = «\"30s\"»", unreadable("Percent", "30s")),
            // An argument.
            (
                "pause(«\"5 minutes\"»)",
                unreadable("Duration", "5 minutes"),
            ),
        ],
    );
}

/// "A literal is checked against every WAI-ARIA 1.2 role when you compile" (API reference → 19.2 Rendering and finding).
#[test]
fn a_role_is_one_that_an_element_can_have() {
    assert_rows(
        IN_A_TEST,
        &[
            (
                "Locator found = s.getByRole(\"button\")",
                &[
                    "s: Screen",
                    "\"button\": AriaRole",
                    "s.getByRole(\"button\"): Locator",
                ],
            ),
            (
                "Locator found = s.getByRole(\"listitem\")",
                &[
                    "s: Screen",
                    "\"listitem\": AriaRole",
                    "s.getByRole(\"listitem\"): Locator",
                ],
            ),
            (
                "Locator found = s.getByRole(\"heading\")",
                &[
                    "s: Screen",
                    "\"heading\": AriaRole",
                    "s.getByRole(\"heading\"): Locator",
                ],
            ),
            // A helper may take one.
            (
                "Locator found = s.getByRole(role)",
                &["s: Screen", "role: AriaRole", "s.getByRole(role): Locator"],
            ),
        ],
        vec![
            (
                "Locator found = s.getByRole(«\"buton\"»)",
                near_role("buton", "button"),
            ),
            (
                "Locator found = s.getByRole(«\"headding\"»)",
                near_role("headding", "heading"),
            ),
            (
                "Locator found = s.getByRole(«\"list-item\"»)",
                near_role("list-item", "listitem"),
            ),
            // The names of elements, which are no roles.
            ("Locator found = s.getByRole(«\"input\"»)", no_role("input")),
            (
                "Locator found = s.getByRole(«\"select\"»)",
                no_role("select"),
            ),
            // It has no `parse`, so the error names none.
            (
                "Locator found = s.getByRole(«name»)",
                vec![
                    T010::Mismatch {
                        found: "string",
                        expected: "AriaRole",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

#[test]
fn a_time_zone_is_one_that_has_a_name() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "TimeZone zone = \"Asia/Kolkata\"",
                &["\"Asia/Kolkata\": TimeZone"],
            ),
            (
                "TimeZone zone = \"America/Argentina/Buenos_Aires\"",
                &["\"America/Argentina/Buenos_Aires\": TimeZone"],
            ),
            ("TimeZone zone = \"UTC\"", &["\"UTC\": TimeZone"]),
            // An older name, which computers still give.
            (
                "TimeZone zone = \"Asia/Calcutta\"",
                &["\"Asia/Calcutta\": TimeZone"],
            ),
        ],
        vec![
            (
                "TimeZone zone = «\"Asia/Kolkatta\"»",
                near_zone("Asia/Kolkatta", "Asia/Kolkata"),
            ),
            (
                "TimeZone zone = «\"Europe/Londn\"»",
                near_zone("Europe/Londn", "Europe/London"),
            ),
            (
                "TimeZone zone = «\"America/New York\"»",
                near_zone("America/New York", "America/New_York"),
            ),
            // No near name: `EST` is another zone.
            ("TimeZone zone = «\"PST\"»", no_zone("PST")),
            ("TimeZone zone = «\"+05:30\"»", no_zone("+05:30")),
        ],
    );
}

#[test]
fn the_zone_of_a_moment_is_read_too() {
    assert_rows(
        IN_SHOW,
        &[(
            "ZonedDateTime starts = \"2026-10-03T09:30+05:30[Asia/Kolkata]\"",
            &["\"2026-10-03T09:30+05:30[Asia/Kolkata]\": ZonedDateTime"],
        )],
        vec![
            (
                "ZonedDateTime starts = «\"2026-10-03T09:30+05:30[Asia/Kolkatta]\"»",
                near_zone("Asia/Kolkatta", "Asia/Kolkata"),
            ),
            (
                "ZonedDateTime starts = «\"2026-10-03T09:30-08:00[PST]\"»",
                no_zone("PST"),
            ),
            // One mistake at a time, the first one first.
            (
                "ZonedDateTime starts = «\"2026-13-03T09:30+05:30[Asia/Kolkatta]\"»",
                vec![T040::Month { month: "13" }.into()],
            ),
            (
                "ZonedDateTime starts = «\"2026-10-03T24:30+05:30[Asia/Kolkatta]\"»",
                vec![T040::Time { time: "24:30" }.into()],
            ),
        ],
    );
}

/// "Only a literal is read this way" (rule 3).
#[test]
fn a_string_is_no_such_value() {
    assert_rows(
        IN_SHOW,
        &[(
            "Duration wait = 30s\n  string text = input",
            &["30s: Duration", "input: string"],
        )],
        vec![
            (
                "Duration wait = «input»",
                vec![
                    T010::StringForText {
                        found: "string",
                        expected: "Duration",
                    }
                    .into(),
                ],
            ),
            (
                "TimeZone zone = «input»",
                vec![
                    T010::StringForText {
                        found: "string",
                        expected: "TimeZone",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

/// The lists that the names are looked up in. Each says itself where it's from.
#[test]
fn each_name_is_in_its_list_once_and_in_order() {
    let roles = include_str!("../../../laros-types/src/infer/text/roles.list");
    let zones = include_str!("../../../laros-types/src/infer/text/time_zones.list");
    for list in [roles, zones] {
        let lines = list.lines().filter(|line| !line.starts_with('#'));
        let names: Vec<&str> = lines.flat_map(str::split_whitespace).collect();
        assert!(!names.is_empty());
        let out_of_order: Vec<_> = names.windows(2).filter(|two| two[0] >= two[1]).collect();
        assert!(out_of_order.is_empty(), "{out_of_order:?}");
    }
}
