//! Texts that are a value of another type where that's expected, like the `"2026-10-03"` of a `PlainDate`
//! (Language specification → Lexical structure → A string literal as another type's literal).

mod address;
mod time;

use laros_diagnostics::Message;
use laros_hir::StrPart;

use crate::ty::{Prim, Ty, TypeDefId};

/// The library's types that a text can be a value of.
const WRITTEN_AS_TEXT: [&str; 12] = [
    "AriaRole",
    "Duration",
    "Instant",
    "Link",
    "Percent",
    "PlainDate",
    "PlainDateTime",
    "PlainTime",
    "Size",
    "TimeZone",
    "Url",
    "ZonedDateTime",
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
    WRITTEN_AS_TEXT.contains(&name).then_some(name)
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

/// What's wrong with `text`, which is written as a value of `ty`. Only addresses, dates and times are read.
pub(super) fn mistake_in_text(ty: &Ty, text: &str) -> Option<Message> {
    match written_as_text(ty)? {
        "Link" => address::mistake_in_address(text),
        name => time::mistake_in_time(name, text),
    }
}

/// The text that `parts` make, with `@{…}` for each value in it.
pub(super) fn text_of(parts: &[StrPart]) -> String {
    let texts = parts.iter().map(|part| match part {
        StrPart::Text(text) => text.as_str(),
        StrPart::Interp(_) => "@{…}",
    });
    texts.collect()
}
