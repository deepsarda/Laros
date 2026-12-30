//! Reads a date or a time that's written as a text, so that a mistake in it is an error when the app is built
//! (Language specification → Lexical structure → A string literal as another type's literal).

use laros_diagnostics::{Message, messages::T040};

/// One text of each type that this reads, as `T.parse` takes it.
const EXAMPLES: [(&str, &str); 5] = [
    ("Instant", "2026-10-03T04:00:00Z"),
    ("PlainDate", "2026-10-03"),
    ("PlainDateTime", "2026-10-03T09:30"),
    ("PlainTime", "09:30"),
    ("ZonedDateTime", "2026-10-03T09:30+05:30[Asia/Kolkata]"),
];

/// What's wrong with `text`, which stands where the type called `ty` goes. `None` for every other type too.
pub(super) fn mistake_in_time(ty: &str, text: &str) -> Option<Message> {
    let (ty, example) = EXAMPLES.into_iter().find(|(it, _)| *it == ty)?;
    let Some((date, time)) = date_and_time(ty, text) else {
        let r#type = ty;
        return Some(
            T040::Unreadable {
                text,
                r#type,
                example,
            }
            .into(),
        );
    };
    if let Some(date) = date {
        let (year, month, day) = (&date[..4], &date[5..7], number(&date[8..]));
        let Some(days) = days_in(number(year), number(month)) else {
            return Some(T040::Month { month }.into());
        };
        if day == 0 || day > days {
            return Some(T040::Day { date, days }.into());
        }
    }
    let clock = time?.split('.').next()?;
    let mut parts = clock.split(':').map(number);
    let is_right = parts.next()? < 24 && parts.all(|part| part < 60);
    (!is_right).then(|| T040::Time { time: clock }.into())
}

/// The date and the time that `text` holds, as far as `ty` has them. `None` where it's written in another way.
fn date_and_time<'a>(ty: &str, text: &'a str) -> Option<(Option<&'a str>, Option<&'a str>)> {
    let (date, time) = match ty {
        "PlainDate" => (Some(text), None),
        "PlainTime" => (None, Some(text)),
        _ => {
            let (date, time) = text.split_once('T')?;
            let time = match ty {
                "Instant" => without_offset(time)?,
                "ZonedDateTime" => {
                    let (time, _) = time.strip_suffix(']')?.split_once('[')?;
                    without_offset(time).unwrap_or(time)
                }
                _ => time,
            };
            (Some(date), Some(time))
        }
    };
    let is_date = |date: &str| is_like(date, "0000-00-00");
    let is_time = |time: &str| match time.split_once('.') {
        Some((clock, fraction)) => {
            is_like(clock, "00:00:00")
                && is_like(fraction, &"000000000"[..fraction.len().clamp(1, 9)])
        }
        None => is_like(time, "00:00") || is_like(time, "00:00:00"),
    };
    (date.is_none_or(is_date) && time.is_none_or(is_time)).then_some((date, time))
}

/// `time` without the `Z` or the `+05:30` at its end.
fn without_offset(time: &str) -> Option<&str> {
    time.strip_suffix('Z').or_else(|| {
        let (clock, offset) = time.split_at(time.find(['+', '-'])?);
        is_like(&offset[1..], "00:00").then_some(clock)
    })
}

/// Whether `text` has a digit wherever `picture` has one, and else the same signs.
fn is_like(text: &str, picture: &str) -> bool {
    let mut both = text.bytes().zip(picture.bytes());
    text.len() == picture.len()
        && both.all(|(sign, like)| sign == like || (like == b'0' && sign.is_ascii_digit()))
}

/// The number that `digits` write.
fn number(digits: &str) -> u32 {
    digits.parse().unwrap_or_default()
}

/// How many days the month has. `None` where there's no such month.
const fn days_in(year: u32, month: u32) -> Option<u32> {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            Some(29)
        }
        2 => Some(28),
        4 | 6 | 9 | 11 => Some(30),
        1..=12 => Some(31),
        _ => None,
    }
}
