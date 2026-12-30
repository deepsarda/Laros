//! A value that a short piece of code makes into what's expected: a moment into its date, a number into an amount of
//! money, bytes into a text. The error writes that code out (API reference → 3.4 `format`, below its table), so each row
//! is checked with it in place too.

use laros_diagnostics::NoteId;
use laros_diagnostics::messages::T010;

use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Order { Instant placedAt; Instant? sentAt; number paid }
function string line(Money<Inr> amount) { return format.money(amount) }
function void show(Order order, ZonedDateTime meeting, Money<Inr> price, Duration wait, number count, string typed, Bytes digest) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

const IN_A_ZONE: &[&str] = &[
    " for the visitor's zone. For a fixed one, write `TimeZone(\"Asia/Kolkata\")` in place of `time.zone()`",
];
const IN_COINS: &[&str] = &[", which counts the smallest coin, like paise or cents"];
const AS_TYPED: &[&str] = &[". `Money.of` gives `null` when the text isn't an amount"];
const IN_MS: &[&str] =
    &[" for milliseconds. A length that's always the same has its unit behind it, like `30s`"];
const IN_SECONDS: &[&str] = &[" for its seconds, or `/ 1ms` for its milliseconds"];
const AS_TEXT: &[&str] = &[
    " for hex, like most signatures. To compare two of them, use `crypto.safeEqual`.",
    "For base64, write `.toBase64()` in place of `.toHex()`.",
    "For the text that the bytes are, put them in `string.from( )`",
];
const OF_TEXT: &[&str] = &[
    " for hex, like most signatures. `Bytes.fromHex` gives `null` when the text isn't hex.",
    "For base64, write `Bytes.fromBase64` in place of `Bytes.fromHex`, which may give `null` too.",
    "For the bytes of any other text, write `Bytes.from( )`",
];

/// A line with its one wrong value marked, the type of that value and the one that's expected, what the error writes in
/// front of the value and behind it, and the rest of the advice.
type Row = (
    &'static str,
    [&'static str; 2],
    [&'static str; 2],
    &'static [&'static str],
);

#[rustfmt::skip]
const ROWS: &[Row] = &[
    ("ZonedDateTime day = «order.placedAt»", ["Instant", "ZonedDateTime"], ["", ".in(time.zone())"], IN_A_ZONE),
    ("PlainDate day = «order.placedAt»", ["Instant", "PlainDate"], ["", ".in(time.zone()).date"], IN_A_ZONE),
    ("PlainTime day = «order.placedAt»", ["Instant", "PlainTime"], ["", ".in(time.zone()).time"], IN_A_ZONE),
    ("PlainDateTime day = «order.placedAt»", ["Instant", "PlainDateTime"], ["", ".in(time.zone()).dateTime"], IN_A_ZONE),
    // One that may be missing stays so.
    ("PlainDate? day = «order.sentAt»", ["Instant?", "PlainDate?"], ["", "?.in(time.zone()).date"], IN_A_ZONE),
    // Each of these takes several types, and the shortest step leads to this one.
    ("string day = format.date(«order.placedAt»)", ["Instant", "ZonedDateTime"], ["", ".in(time.zone())"], IN_A_ZONE),
    ("string day = format.time(«order.placedAt»)", ["Instant", "ZonedDateTime"], ["", ".in(time.zone())"], IN_A_ZONE),
    ("string day = format.dateTime(«order.placedAt»)", ["Instant", "ZonedDateTime"], ["", ".in(time.zone())"], IN_A_ZONE),
    ("PlainDate day = «meeting»", ["ZonedDateTime", "PlainDate"], ["", ".date"], &[""]),
    ("Instant start = «meeting»", ["ZonedDateTime", "Instant"], ["", ".instant"], &[""]),
    ("Money<Inr> total = «order.paid»", ["number", "Money<Inr>"], ["Money(", ", Inr)"], IN_COINS),
    ("Money<Usd> total = «order.paid»", ["number", "Money<Usd>"], ["Money(", ", Usd)"], IN_COINS),
    ("string total = line(«500»)", ["number", "Money<Inr>"], ["Money(", ", Inr)"], IN_COINS),
    // An amount in any currency: what isn't known is never written as `Unknown`.
    ("string total = format.money(«order.paid»)", ["number", "Money"], ["Money(", ", Inr)"], IN_COINS),
    // What counts in place of `null` is only written where `null` can't go.
    ("Money<Inr> total = «typed»", ["string", "Money<Inr>"], ["Money.of(", ", Inr) ?? Money(0, Inr)"], AS_TYPED),
    ("Money<Usd> total = «typed»", ["string", "Money<Usd>"], ["Money.of(", ", Usd) ?? Money(0, Usd)"], AS_TYPED),
    ("Money<Inr>? total = «typed»", ["string", "Money<Inr>?"], ["Money.of(", ", Inr)"], AS_TYPED),
    ("number coins = «price»", ["Money<Inr>", "number"], ["", ".minor"], IN_COINS),
    ("number coins = «price + price»", ["Money<Inr>", "number"], ["(", ").minor"], IN_COINS),
    ("Duration rest = «count»", ["number", "Duration"], ["", " * 1ms"], IN_MS),
    ("Duration rest = «count + 1»", ["number", "Duration"], ["(", ") * 1ms"], IN_MS),
    ("Duration rest = «500»", ["number", "Duration"], ["", "ms"], IN_MS),
    ("number seconds = «wait»", ["Duration", "number"], ["", " / 1s"], IN_SECONDS),
    ("string signature = «digest»", ["Bytes", "string"], ["", ".toHex()"], AS_TEXT),
    ("string signature = «crypto.hmac(typed, using: \"key\")»", ["Bytes", "string"], ["", ".toHex()"], AS_TEXT),
    ("Bytes sent = «typed»", ["string", "Bytes"], ["Bytes.fromHex(", ") ?? Bytes.from(\"\")"], OF_TEXT),
    ("Bytes? sent = «typed»", ["string", "Bytes?"], ["Bytes.fromHex(", ")"], OF_TEXT),
    ("boolean isRight = crypto.safeEqual(digest, «typed»)", ["string", "Bytes"], ["Bytes.fromHex(", ") ?? Bytes.from(\"\")"], OF_TEXT),
];

#[test]
fn the_error_writes_the_step_and_the_line_is_right_with_it() {
    let mut wrong = Vec::new();
    let mut followed = Vec::new();
    for &(line, [found, expected], [before, after], why) in ROWS {
        let (front, rest) = line.split_once('«').expect("a mark");
        let (value, behind) = rest.split_once('»').expect("its end");
        let says = T010::OneStepAway {
            found,
            expected,
            before,
            value,
            after,
            why: NoteId::Lines.with(why.iter().copied()),
        };
        wrong.push((line, says.into()));
        followed.push(format!("{front}{before}{value}{after}{behind}"));
    }
    let rows = wrong.into_iter().zip(&followed);
    let rows = rows.map(|((line, says), right)| (line, says, &**right));
    IN_SHOW.assert_mistakes(rows.collect());
}

/// What the rest of the advice offers, in place of the step.
#[test]
fn the_other_ways_that_the_error_names_are_right_too() {
    IN_SHOW.assert_right(&[
        "ZonedDateTime day = order.placedAt.in(TimeZone(\"Asia/Kolkata\"))",
        "PlainDate day = order.placedAt.in(TimeZone(\"Asia/Kolkata\")).date",
        "Duration rest = 30s",
        "number milliseconds = wait / 1ms",
        "string signature = digest.toBase64()",
        "string signature = string.from(digest)",
        "Bytes sent = Bytes.fromBase64(typed) ?? Bytes.from(\"\")",
        "Bytes? sent = Bytes.fromBase64(typed)",
        "Bytes sent = Bytes.from(typed)",
        // The same advice in the sentences about `number.parse`, `Link.parse` and the other `parse` functions.
        "number age = number.parse(typed) ?? 0",
        "Link next = Link.parse(typed) ?? \"/\"",
        "PlainDate day = PlainDate.parse(typed) ?? meeting.date",
        "boolean isRight = crypto.safeEqual(digest.toHex(), typed)",
        "boolean isRight = crypto.safeEqual(digest, crypto.hmac(typed, using: \"key\"))",
    ]);
}
