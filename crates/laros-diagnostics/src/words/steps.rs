//! What turns a value into one of a type that it's close to, like an `Instant` into a date. The two types decide, so
//! only the type checker asks.

/// What to write around a value: "Write `«before»«value»«after»`«why»."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub before: &'static str,
    /// An `Inr` in it stands for the currency that's asked for.
    pub after: &'static str,
    pub why: &'static str,
}

/// What makes a value of the library's type `from` one of its type `to`, if the table has it.
#[must_use]
pub fn step_between(from: &str, to: &str) -> Option<Step> {
    let mut rows = ROWS.iter();
    let &[.., before, after, why] = rows.find(|row| row[..2] == [from, to])?;
    Some(Step { before, after, why })
}

const IN_A_ZONE: &str = " for the visitor's zone. For a fixed one, write `TimeZone(\"Asia/Kolkata\")` in place of `time.zone()`";
const IN_COINS: &str = ", which counts the smallest coin, like paise or cents";
const AS_TYPED: &str = ", which is `null` when the text isn't an amount";
const IN_MS: &str =
    " for milliseconds. A length that's always the same has its unit behind it, like `30s`";
const IN_SECONDS: &str = " for its seconds, or `/ 1ms` for its milliseconds";

/// The two types, and what a [`Step`] has.
#[rustfmt::skip]
const ROWS: [[&str; 5]; 11] = [
    ["Instant", "ZonedDateTime", "", ".in(time.zone())", IN_A_ZONE],
    ["Instant", "PlainDate", "", ".in(time.zone()).date", IN_A_ZONE],
    ["Instant", "PlainTime", "", ".in(time.zone()).time", IN_A_ZONE],
    ["Instant", "PlainDateTime", "", ".in(time.zone()).dateTime", IN_A_ZONE],
    ["ZonedDateTime", "PlainDate", "", ".date", ""],
    ["ZonedDateTime", "Instant", "", ".instant", ""],
    ["number", "Money", "Money(", ", Inr)", IN_COINS],
    ["string", "Money", "Money.of(", ", Inr)", AS_TYPED],
    ["Money", "number", "", ".minor", IN_COINS],
    ["number", "Duration", "", " * 1ms", IN_MS],
    ["Duration", "number", "", " / 1s", IN_SECONDS],
];
