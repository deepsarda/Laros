//! Texts that are a value of another type where that's expected, like the `"2026-10-03"` of a `PlainDate`
//! (Language specification → Lexical structure → A string literal as another type's literal).

mod address;
mod listed;
mod pattern;
mod time;

use laros_diagnostics::{Message, messages::T040};
use laros_hir::{Literal, StrPart};

use crate::ty::{Prim, Ty, TypeDefId};

pub(super) use pattern::mistake_in_regex;

/// The library's types that a text can be a value of, each with such a text.
const WRITTEN_AS_TEXT: [(&str, &str); 12] = [
    ("AriaRole", "button"),
    ("Duration", "30s"),
    ("Instant", "2026-10-03T04:00:00Z"),
    ("Link", "/blog"),
    ("Percent", "40pct"),
    ("PlainDate", "2026-10-03"),
    ("PlainDateTime", "2026-10-03T09:30"),
    ("PlainTime", "09:30"),
    ("Size", "5MB"),
    ("TimeZone", "Asia/Kolkata"),
    ("Url", "https://example.com"),
    ("ZonedDateTime", "2026-10-03T09:30+05:30[Asia/Kolkata]"),
];

/// The name of the library's type that `ty` is, or may be `null` or labeled, if its values are written as texts.
pub(super) fn written_as_text(ty: &Ty) -> Option<&'static str> {
    let ty = if let Ty::Nullable(inner) | Ty::Pii(inner) = ty {
        inner
    } else {
        ty
    };
    let Ty::Adt(adt) = ty else {
        return None;
    };
    let TypeDefId::Std(id) = adt.def else {
        return None;
    };
    let name = id.name();
    let is_one = WRITTEN_AS_TEXT.iter().any(|&(it, _)| it == name);
    is_one.then_some(name)
}

/// The type of a text written where `expected` is: a `string`, or one of those types. Only an address may have
/// values in it.
pub(super) fn type_of_text(expected: Option<&Ty>, has_values: bool) -> Ty {
    let wanted = expected.filter(|expected| {
        let name = written_as_text(expected);
        name.is_some_and(|name| !has_values || matches!(name, "Link" | "Url"))
    });
    wanted.cloned().unwrap_or(Ty::Prim(Prim::String))
}

/// What stands for a value in the text of its parts.
const VALUE: &str = "@{…}";

/// The text that `parts` make, with `@{…}` for each value in it.
pub(super) fn text_of(parts: &[StrPart]) -> String {
    let texts = parts.iter().map(|part| match part {
        StrPart::Text(text) => text.as_str(),
        StrPart::Interp(_) => VALUE,
    });
    texts.collect()
}

/// What's wrong with `text`, which is written as a value of `ty`.
pub(super) fn mistake_in_text(ty: &Ty, text: &str) -> Option<Message> {
    // A message can't show nothing.
    let shown = if text.is_empty() { "\"\"" } else { text };
    match written_as_text(ty)? {
        "AriaRole" => listed::mistake_in_role(shown),
        "TimeZone" => listed::mistake_in_zone(shown),
        "Link" => address::mistake_in_address(text),
        "Url" => address::mistake_in_url(shown),
        ty @ ("Duration" | "Percent" | "Size") => mistake_in_unit(ty, shown),
        ty => time::mistake_in_time(ty, shown),
    }
}

/// What's wrong with `text`, which stands where a number with a unit goes. It's written as without quotes.
fn mistake_in_unit(ty: &str, text: &str) -> Option<Message> {
    let is_right = match Literal::from_text_with_unit(text) {
        Some(Literal::Duration { .. }) => ty == "Duration",
        Some(Literal::Percent(_)) => ty == "Percent",
        Some(Literal::Size { .. }) => ty == "Size",
        _ => false,
    };
    (!is_right).then(|| unreadable(ty, text))
}

/// Says that `text` isn't written as a value of `ty` is, and shows one that is.
fn unreadable(ty: &str, text: &str) -> Message {
    let of_type = WRITTEN_AS_TEXT.iter().find(|&&(it, _)| it == ty);
    let example = of_type.map_or("", |&(_, example)| example);
    T040::Unreadable {
        text,
        r#type: ty,
        example,
    }
    .into()
}
