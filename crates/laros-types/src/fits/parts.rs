//! The first part of a type that can't do what a place asks of the whole: be compared by `==`, or be written as JSON.
//! A value has all its parts, so one function anywhere in it is enough.

use std::collections::BTreeSet;

use laros_base::Name;

use crate::decl::{DeclDb, TypeDeclKind, UnionMemberKind};
use crate::library::is_written_with_braces;
use crate::packages::is_of_a_package;
use crate::ty::{Ty, TypeDefId};

use super::MOST_TYPES;

/// A part of a type, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Part {
    /// All of it: a function, a `Markup`, or a list of those.
    Whole(Ty),
    /// A type parameter, which could stand for a function.
    Param(Ty),
    /// A field of the record or the case `of`. One further inside is written with its way there:
    /// `settings.onSave`.
    Field { of: Ty, field: String, holds: Ty },
}

/// The first part of `ty`, in the order in which it's written, whose type `is_it` says yes to. A function is always
/// one, and so are a value of a package and what a type parameter stands for.
pub(super) fn first_part(
    db: &dyn DeclDb,
    ty: &Ty,
    is_it: &dyn Fn(&TypeDefId) -> bool,
) -> Option<Part> {
    let mut search = Search {
        db,
        is_it,
        read: BTreeSet::new(),
    };
    search.first_in(ty, None)
}

struct Search<'a> {
    db: &'a dyn DeclDb,
    is_it: &'a dyn Fn(&TypeDefId) -> bool,
    /// The types whose fields are looked at already. Records that name each other would be read again on each way
    /// from one to another.
    read: BTreeSet<Ty>,
}

/// A declaration while its fields are read, with what its type parameters stand for.
struct Reading<'a> {
    def: &'a TypeDefId,
    args: &'a [Ty],
    /// The declaration that this one is written in, where `args` have their meaning.
    from: Option<&'a Self>,
    /// The same as `args`, with the types that the parameters of the declarations around this one stand for.
    used: &'a [Ty],
}

impl Reading<'_> {
    fn reads(&self, def: &TypeDefId) -> bool {
        self.def == def || self.from.is_some_and(|from| from.reads(def))
    }
}

impl Search<'_> {
    fn first_in(&mut self, ty: &Ty, reading: Option<&Reading<'_>>) -> Option<Part> {
        laros_base::maybe_grow(|| match ty {
            Ty::Fn(_) | Ty::JsValue => Some(Part::Whole(as_used(ty, reading))),
            Ty::Param(param) => match reading {
                None => Some(Part::Param(ty.clone())),
                Some(reading) => {
                    let arg = reading.args.get(param.0 as usize)?;
                    self.first_in(arg, reading.from)
                }
            },
            Ty::Nullable(inner) | Ty::Pii(inner) | Ty::Owned(inner) => {
                self.first_in(inner, reading)
            }
            Ty::Adt(adt) => {
                let whole = as_used(ty, reading);
                if (self.is_it)(&adt.def) {
                    return Some(Part::Whole(whole));
                }
                if !is_written_with_braces(&adt.def) {
                    // Like a `List` or a `Map`: its values are all that's in it.
                    let mut inside = adt.args.iter();
                    let found = inside.find_map(|arg| self.first_in(arg, reading))?;
                    return Some(match found {
                        Part::Whole(_) => Part::Whole(whole),
                        Part::Param(_) | Part::Field { .. } => found,
                    });
                }
                // It has the same fields further inside as here.
                if reading.is_some_and(|reading| reading.reads(&adt.def))
                    || self.read.len() >= MOST_TYPES
                    || !self.read.insert(whole.clone())
                {
                    return None;
                }
                let used: Vec<_> = adt.args.iter().map(|arg| as_used(arg, reading)).collect();
                let reading = Reading {
                    def: &adt.def,
                    args: &adt.args,
                    from: reading,
                    used: &used,
                };
                self.first_in_fields(&reading, &whole)
            }
            Ty::Prim(_)
            | Ty::Void
            | Ty::Never
            | Ty::Unknown
            | Ty::SelfTy
            | Ty::Var(_)
            | Ty::CatchErr(_) => None,
        })
    }

    /// The same for the fields of the declaration that's read, whose type is `whole`.
    fn first_in_fields(&mut self, reading: &Reading<'_>, whole: &Ty) -> Option<Part> {
        let declared = self.db.type_decl(reading.def.key()?)?;
        match &declared.kind {
            TypeDeclKind::Record { fields, .. } | TypeDeclKind::Collection { fields } => fields
                .iter()
                .find_map(|it| self.first_in_field(&it.name, &it.ty, reading, whole)),
            TypeDeclKind::Union { members, .. } => {
                members.iter().find_map(|member| match &member.kind {
                    UnionMemberKind::TypeCase { ty } | UnionMemberKind::TaggedObject { ty, .. } => {
                        self.first_in(ty, Some(reading))
                    }
                    // A text, or one that the package doesn't list.
                    UnionMemberKind::NewCase { .. } if is_of_a_package(reading.def) => None,
                    UnionMemberKind::NewCase { fields, .. } => fields
                        .iter()
                        .find_map(|it| self.first_in_field(&it.name, &it.ty, reading, whole)),
                })
            }
            TypeDeclKind::Newtype { inner, .. } => self.first_in(inner, Some(reading)),
            TypeDeclKind::Foreign { .. } => Some(Part::Whole(whole.clone())),
            TypeDeclKind::Interface { .. } | TypeDeclKind::Store { .. } => None,
        }
    }

    fn first_in_field(
        &mut self,
        name: &Name,
        ty: &Ty,
        reading: &Reading<'_>,
        whole: &Ty,
    ) -> Option<Part> {
        let (field, holds) = match self.first_in(ty, Some(reading))? {
            found @ Part::Param(_) => return Some(found),
            Part::Whole(holds) => (name.to_string(), holds),
            Part::Field { field, holds, .. } => (format!("{name}.{field}"), holds),
        };
        let of = whole.clone();
        Some(Part::Field { of, field, holds })
    }
}

/// `ty`, which stands in a declaration, with the types that its type parameters stand for.
fn as_used(ty: &Ty, reading: Option<&Reading<'_>>) -> Ty {
    ty.subst_params(reading.map_or(&[], |reading| reading.used))
}
