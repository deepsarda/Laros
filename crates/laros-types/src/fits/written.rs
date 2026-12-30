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

/// A place that writes its values as JSON, or reads them from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeptAs {
    /// JSON that the code asks for: `json.stringify(cart)`.
    Json,
    Cookie,
    Session,
    /// A `local` field, which the browser has room for only a few megabytes of.
    LocalField,
    /// The body of a request or an answer: `http.post<void>(url, body: contact)`.
    Body,
    /// A line of the log, which hides what's personal and what's secret.
    Log,
    /// What a function reads: `json.parse<Config>(text)`.
    Read,
    /// What an exposed function takes.
    Input,
    /// What an exposed function gives, at the end or while it runs.
    Answer,
}

impl KeptAs {
    /// What can't be done with the value, as it stands behind "can't be".
    const fn verb(self) -> &'static str {
        match self {
            Self::Json => "written as JSON",
            Self::Cookie => "kept in a cookie",
            Self::Session => "kept in the session",
            Self::LocalField => "kept in a `local` field",
            Self::Body => "sent as a body",
            Self::Log => "written to the log",
            Self::Read => "read from JSON",
            Self::Input => "sent to a server",
            Self::Answer => "sent to the browser",
        }
    }

    fn takes(self, def: &TypeDefId) -> bool {
        let TypeDefId::Std(id) = def else { return true };
        let too: &[StdId] = match self {
            Self::LocalField => return id.has_json_form() && *id != StdId::BYTES,
            Self::Log => &[StdId::PASSWORD],
            Self::Input => &[StdId::PASSWORD, StdId::UPLOAD],
            Self::Json | Self::Cookie | Self::Session | Self::Body | Self::Read | Self::Answer => {
                &[]
            }
        };
        id.has_json_form() || too.contains(id)
    }
}

/// A place that has its value as one text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WrittenIn<'a> {
    /// The address of a page: `url mut string search = ""`.
    UrlField,
    TagParam,
    /// One part of the path of an address: `/orders/42`.
    Path,
    /// Behind the `?` of an address, for a function that answers it: `/orders?status=Open`.
    Query,
    /// The field of this name of a form.
    FormField(&'a str, FormOf),
}

/// Who a form comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FormOf {
    /// A page of the app: `formFor(send)`.
    Page,
    /// Anybody, who can send a name several times: `req.form<IncomingSms>()`.
    Request,
}

impl WrittenIn<'_> {
    /// The place, as it stands behind "it can't be".
    fn name(self) -> String {
        match self {
            Self::UrlField => "a `url` field".to_owned(),
            Self::TagParam => "a tag's parameter".to_owned(),
            Self::Path => "a part of an address".to_owned(),
            Self::Query => "behind the `?` of an address".to_owned(),
            Self::FormField(name, _) => format!("the field `{name}` of a form"),
        }
    }

    /// Whether it takes a value of the type `ty`.
    fn takes(self, db: &dyn DeclDb, ty: &Ty) -> bool {
        let has_form = |ty| has_text_form(db, ty);
        let in_a_set = |ty| set_item(ty).is_some_and(has_form);
        match self {
            Self::TagParam | Self::Path => has_form(ty),
            // An address can have the same name several times.
            Self::UrlField | Self::Query => {
                has_form(ty) || in_a_set(ty) || as_list_ty(ty).is_some_and(has_form)
            }
            Self::FormField(_, form) => {
                let ty = ty.behind_null();
                let item = as_list_ty(ty);
                has_form(ty)
                    || in_a_set(ty)
                    || (form == FormOf::Request && item.is_some_and(has_form))
                    || is_std_named(ty, "Password")
                    || is_std_named(item.unwrap_or(ty), "Upload")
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
    // A file that is the whole body is sent as it is.
    if place == KeptAs::Body && is_std_named(ty.without_labels().behind_null(), "Upload") {
        return None;
    }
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
    let is_asked_elsewhere = is_labeled && !matches!(place, WrittenIn::FormField(..));
    if is_open || is_asked_elsewhere || place.takes(db, &ty) {
        return None;
    }
    let (what, name) = (whole(&ty, &print), place.name());
    let could_be_a_set = as_list_ty(ty.behind_null()).filter(|item| has_text_form(db, item));
    Some(if is_std_named(ty.behind_null(), "Money") {
        T042::Amount { place: name }.into()
    } else if let Some(item) = could_be_a_set
        && let WrittenIn::FormField(field, _) = place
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
