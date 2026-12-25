//! What's said of a type that has to be declared before it can be written: `User | Admin`,
//! `{ id: string }`, `Pick<User, "id">`. Its declaration goes where the file may have one, and in a
//! place that takes only some types, another one is written.

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, Message, NoteId, enough_to_show,
    messages::{S153, S172},
};

use crate::parser::foreign::laros_type::LarosType;
use crate::parser::foreign::report::{quote_line, written_in};
use crate::parser::{Parser, note};

/// Which types may stand in a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Takes {
    /// Any that a value can have.
    AnyType,
    /// One that has a text form, as an environment variable's does (API reference → 5.2 The
    /// text-form rule): no record, no list, and a union only where no case holds data.
    TextForm,
}

/// Reports `whole`, which holds the type `ty`, if something has to be declared before a type can
/// stand there, and returns whether it does. `write` is what to write in `whole` then, and the place
/// `takes` that type.
pub(crate) fn report_undeclared(
    p: &mut Parser<'_>,
    whole: TextRange,
    ty: &LarosType,
    write: String,
    takes: Takes,
) -> bool {
    if let Some(declared) = &ty.declares {
        let written = quote_type(p, declared.written);
        let fix = what_to_declare(p, ty, write, takes);
        let message: Message = if declared.is_record {
            S172 {
                found: written,
                fix,
            }
            .into()
        } else {
            S153 {
                found: written,
                why: NoteId::PipesJoinTypesInUnions,
                fix,
            }
            .into()
        };
        p.error_at(message, whole);
        return true;
    }
    if let Some(made) = ty.made_of_another {
        let written = quote_type(p, made);
        let fix = what_to_declare(p, ty, write, takes);
        let message = S153 {
            found: written,
            why: NoteId::NoTypeOutOfAnother,
            fix,
        };
        p.error_at(message, whole);
        return true;
    }
    false
}

/// The advice for the type `ty`, which has to be declared: its declaration, and where that goes, with
/// what to `write` in its place. Where the place `takes` no such type, it's the one to write instead.
fn what_to_declare(p: &Parser<'_>, ty: &LarosType, write: String, takes: Takes) -> Arg {
    if takes == Takes::TextForm && !has_text_form(ty) {
        let example = write.replacen(&ty.text, &like_in_text(ty), 1);
        return written_in(NoteId::WriteTypeWithTextForm, example);
    }
    let is_here = may_declare_types(p);
    let Some(declared) = &ty.declares else {
        return note(if is_here {
            NoteId::DeclareRecordWithItsFields
        } else {
            NoteId::DeclareRecordInAnotherFile
        });
    };
    let advice = if is_here {
        NoteId::DeclareItLike
    } else {
        NoteId::DeclareItInAnotherFile
    };
    let texts = [declared.example.as_str(), write.as_str()];
    Arg::Note(advice, texts.map(|text| Arg::Text(text.into())).into())
}

/// `write`, which has the type `ty`, with a type that has a text form instead: where the place `takes`
/// only those, and `ty` holds values of another type, as a list does.
pub(super) fn in_text_form(ty: &LarosType, write: &str, takes: Takes) -> Option<String> {
    let holds_others = matches!(ty.text.split_once('<'), Some(("List" | "Map" | "Set", _)));
    (takes == Takes::TextForm && holds_others)
        .then(|| write.replacen(&ty.text, &like_in_text(ty), 1))
}

/// Whether the file may have types of its own. `tokens.lr` holds design tokens and `app.config.lr`
/// the `config`, and neither has a type beside them (Language specification → Modules → File kinds):
/// a type of another file is imported there.
fn may_declare_types(p: &Parser<'_>) -> bool {
    !matches!(p.file().file_name(), "tokens.lr" | "app.config.lr")
}

/// Whether `ty` has a text form once it's declared: it's a union of texts, `"dev" | "prod"`, whose cases
/// are read by their names. Numbers are no names, so a union of those isn't.
fn has_text_form(ty: &LarosType) -> bool {
    ty.is_one_to_declare() && values_of(ty) == Some("string")
}

/// A type that has a text form, for one like `ty` that has none: `string`, or `number` for `1 | 2`.
fn like_in_text(ty: &LarosType) -> String {
    let like = values_of(ty).filter(|_| ty.is_one_to_declare());
    let question = if ty.is_nullable { "?" } else { "" };
    format!("{}{question}", like.unwrap_or("string"))
}

/// The type of each value that `ty` joins, where that's all it does.
fn values_of(ty: &LarosType) -> Option<&'static str> {
    ty.declares.as_ref().and_then(|declared| declared.values)
}

/// The type in `range`, with its lines joined where each starts with a `|` or a `&`, as a long
/// union's do.
fn quote_type(p: &Parser<'_>, range: TextRange) -> Arg {
    let written = &p.text()[range];
    let mut lines = written.lines().map(str::trim);
    let joined = lines
        .clone()
        .skip(1)
        .all(|line| line.starts_with(['|', '&']));
    if !joined || lines.clone().count() == 1 {
        return quote_line(p, range);
    }
    let first = lines.next().unwrap_or_default().to_owned();
    let text = lines.fold(first, |text, line| text + " " + line);
    Arg::Text(enough_to_show(&text).into())
}
