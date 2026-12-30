//! Whether a value can be written where a place needs it as JSON, or as one text (Language specification → Types →
//! How a value is written as JSON; API reference → 5.2 The text-form rule).
//!
//! Where a `Pii` may go is a question of its own, and so is a type that only the caller of generic code knows.

use laros_diagnostics::messages::T042;
use laros_diagnostics::{Arg, Message};
use laros_hir::StdId;

use crate::decl::DeclDb;
use crate::ty::{Ty, TypeDefId};

use super::parts::{Part, first_part};
use super::text::has_text_form;
use super::{as_list_ty, is_std_named, one_of};

/// A place that keeps its values as JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeptAs {
    /// JSON that the code asks for: `json.stringify(cart)`.
    Json,
    Cookie,
    Session,
    /// A `local` field, which the browser has room for only a few megabytes of.
    LocalField,
}

impl KeptAs {
    /// What can't be done with the value, as it stands behind "can't be".
    const fn verb(self) -> &'static str {
        match self {
            Self::Json => "written as JSON",
            Self::Cookie => "kept in a cookie",
            Self::Session => "kept in the session",
            Self::LocalField => "kept in a `local` field",
        }
    }

    fn takes(self, def: &TypeDefId) -> bool {
        let TypeDefId::Std(id) = def else { return true };
        id.has_json_form() && (self != Self::LocalField || *id != StdId::BYTES)
    }
}

/// A place that has its value as one text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WrittenIn<'a> {
    /// The address of a page: `url mut string search = ""`.
    UrlField,
    TagParam,
    /// The field of this name of a form.
    FormField(&'a str),
}

impl WrittenIn<'_> {
    /// The place, as it stands behind "it can't be".
    fn name(self) -> String {
        match self {
            Self::UrlField => "a `url` field".to_owned(),
            Self::TagParam => "a tag's parameter".to_owned(),
            Self::FormField(name) => format!("the field `{name}` of a form"),
        }
    }

    /// Whether it takes a value of the type `ty`.
    fn takes(self, db: &dyn DeclDb, ty: &Ty) -> bool {
        let has_form = |ty| has_text_form(db, ty);
        let in_a_set = |ty| set_item(ty).is_some_and(has_form);
        match self {
            Self::TagParam => has_form(ty),
            // An address can have the same name several times.
            Self::UrlField => has_form(ty) || in_a_set(ty) || as_list_ty(ty).is_some_and(has_form),
            Self::FormField(_) => {
                let ty = ty.behind_null();
                let file = as_list_ty(ty).unwrap_or(ty);
                has_form(ty)
                    || in_a_set(ty)
                    || is_std_named(ty, "Password")
                    || is_std_named(file, "Upload")
            }
        }
    }
}

/// The item of a `Set`.
fn set_item(ty: &Ty) -> Option<&Ty> {
    let Ty::Adt(adt) = ty else { return None };
    adt.args.first().filter(|_| is_std_named(ty, "Set"))
}

/// The error for a value of the type `ty` that's kept as JSON in `place`, where a part of it has no JSON form.
pub(crate) fn without_json_form(
    db: &dyn DeclDb,
    ty: &Ty,
    place: KeptAs,
    print: impl Fn(&Ty) -> Box<str>,
) -> Option<Message> {
    let verb = place.verb();
    match first_part(db, ty, &|def| !place.takes(def))? {
        Part::Param(_) => None,
        Part::Whole(ty) => {
            let what = whole(&ty, print);
            Some(T042::Json { what, verb }.into())
        }
        Part::Field { of, field, holds } => {
            let (ty, inner) = (Arg::Ty(print(&of)), one_of(&holds, print));
            let error = T042::JsonField {
                ty,
                verb,
                field,
                inner,
            };
            Some(error.into())
        }
    }
}

/// The error for a value of the type `ty` that has to be one text in `place`, and has no text form.
pub(crate) fn without_text_form(
    db: &dyn DeclDb,
    ty: &Ty,
    place: WrittenIn<'_>,
    print: impl Fn(&Ty) -> Box<str>,
) -> Option<Message> {
    let is_labeled = ty.any_node(&|part| matches!(part, Ty::Pii(_)));
    let ty = ty.without_labels();
    let is_open = ty.contains_unknown() || ty.contains_param() || ty.contains_var();
    // A form takes personal data, as a person types it in.
    let is_asked_elsewhere = is_labeled && !matches!(place, WrittenIn::FormField(_));
    if is_open || is_asked_elsewhere || place.takes(db, &ty) {
        return None;
    }
    let (what, name) = (whole(&ty, &print), place.name());
    let could_be_a_set = as_list_ty(ty.behind_null()).filter(|item| has_text_form(db, item));
    Some(if is_std_named(ty.behind_null(), "Money") {
        T042::Amount { place: name }.into()
    } else if let Some(item) = could_be_a_set
        && let WrittenIn::FormField(field) = place
    {
        let (item, field) = (Arg::Ty(print(item)), field.to_owned());
        T042::ListInAForm { field, item }.into()
    } else {
        T042::Text { what, place: name }.into()
    })
}

/// A value of the type `ty`, at the start of a sentence.
fn whole(ty: &Ty, print: impl Fn(&Ty) -> Box<str>) -> String {
    if matches!(ty, Ty::Fn(_)) {
        "A function".to_owned()
    } else {
        format!("`{}`", print(ty))
    }
}
