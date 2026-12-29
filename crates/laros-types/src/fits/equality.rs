//! What `==` can't compare in a type (Language specification → Expressions → Comparison and equality,
//! rules 4 and 5). Two values are compared part by part, so one function anywhere in them is enough.

use laros_base::Name;

use crate::decl::{DeclDb, TypeDeclKind, UnionMemberKind};
use crate::library::is_written_with_braces;
use crate::ty::{Ty, TypeDefId};

use super::is_std_named;

/// The first part of a type that can't be compared, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NoEquality {
    /// All of it: a function, a `Markup`, or a list of those.
    Whole(Ty),
    /// A type parameter, which could stand for a function.
    Param(Ty),
    /// A field of the record or the case `of`. One further inside is written with its way there:
    /// `settings.onSave`.
    Field { of: Ty, field: String, holds: Ty },
}

impl NoEquality {
    /// What can't be compared, as it stands behind "can't compare".
    pub(crate) fn what(&self, print: impl Fn(&Ty) -> Box<str>) -> String {
        match self {
            Self::Whole(Ty::Fn(_)) => "functions".to_owned(),
            Self::Whole(ty) => format!("`{}` values", print(ty)),
            Self::Param(param) => {
                let param = print(param);
                format!("two `{param}` values, because `{param}` can be any type, a function too")
            }
            Self::Field { of, field, holds } => {
                let (of, holds) = (print(of), one_of(holds, print));
                format!("two `{of}` values, because the field `{field}` is {holds}")
            }
        }
    }
}

/// One value of the type `ty`, as it stands behind "is".
pub(crate) fn one_of(ty: &Ty, print: impl Fn(&Ty) -> Box<str>) -> String {
    if matches!(ty, Ty::Fn(_)) {
        "a function".to_owned()
    } else if is_std_named(ty, "Markup") {
        "markup".to_owned()
    } else {
        format!("`{}`", print(ty))
    }
}

/// A declaration while its fields are read, with what its type parameters stand for.
struct Reading<'a> {
    def: &'a TypeDefId,
    args: &'a [Ty],
    /// The declaration that this one is written in, where `args` have their meaning.
    from: Option<&'a Self>,
}

impl Reading<'_> {
    fn reads(&self, def: &TypeDefId) -> bool {
        self.def == def || self.from.is_some_and(|from| from.reads(def))
    }
}

/// What can't be compared in values of the type `ty`, the first in the order in which it's written.
pub(crate) fn no_equality(db: &dyn DeclDb, ty: &Ty) -> Option<NoEquality> {
    first_in(db, ty, None)
}

fn first_in(db: &dyn DeclDb, ty: &Ty, reading: Option<&Reading<'_>>) -> Option<NoEquality> {
    laros_base::maybe_grow(|| match ty {
        Ty::Fn(_) | Ty::JsValue => Some(NoEquality::Whole(as_used(ty, reading))),
        Ty::Param(param) => match reading {
            None => Some(NoEquality::Param(ty.clone())),
            Some(reading) => {
                let arg = reading.args.get(param.0 as usize)?;
                first_in(db, arg, reading.from)
            }
        },
        Ty::Nullable(inner) | Ty::Pii(inner) | Ty::Owned(inner) => first_in(db, inner, reading),
        Ty::Adt(adt) => {
            let whole = || as_used(ty, reading);
            if matches!(adt.def, TypeDefId::Std(id) if !id.has_equality()) {
                return Some(NoEquality::Whole(whole()));
            }
            if !is_written_with_braces(&adt.def) {
                // Like a `List` or a `Map`: its values are all that's in it.
                let mut inside = adt.args.iter().filter_map(|arg| first_in(db, arg, reading));
                return inside.next().map(|found| match found {
                    NoEquality::Whole(_) => NoEquality::Whole(whole()),
                    NoEquality::Param(_) | NoEquality::Field { .. } => found,
                });
            }
            // It has the same fields further inside as here.
            if reading.is_some_and(|reading| reading.reads(&adt.def)) {
                return None;
            }
            let reading = Reading {
                def: &adt.def,
                args: &adt.args,
                from: reading,
            };
            first_in_fields(db, &reading, whole)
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

/// The same for the fields of the declaration that's read. `whole` gives its type.
fn first_in_fields(
    db: &dyn DeclDb,
    reading: &Reading<'_>,
    whole: impl Fn() -> Ty,
) -> Option<NoEquality> {
    let declared = db.type_decl(reading.def.key()?)?;
    let in_field = |name: &Name, ty: &Ty| {
        let (field, holds) = match first_in(db, ty, Some(reading))? {
            found @ NoEquality::Param(_) => return Some(found),
            NoEquality::Whole(holds) => (name.to_string(), holds),
            NoEquality::Field { field, holds, .. } => (format!("{name}.{field}"), holds),
        };
        let of = whole();
        Some(NoEquality::Field { of, field, holds })
    };
    match &declared.kind {
        TypeDeclKind::Record { fields, .. } | TypeDeclKind::Collection { fields } => {
            fields.iter().find_map(|it| in_field(&it.name, &it.ty))
        }
        TypeDeclKind::Union { members, .. } => {
            members.iter().find_map(|member| match &member.kind {
                UnionMemberKind::TypeCase { ty } => first_in(db, ty, Some(reading)),
                UnionMemberKind::NewCase { fields, .. } => {
                    fields.iter().find_map(|it| in_field(&it.name, &it.ty))
                }
            })
        }
        TypeDeclKind::Newtype { inner, .. } => first_in(db, inner, Some(reading)),
        TypeDeclKind::Foreign { .. } => Some(NoEquality::Whole(whole())),
        TypeDeclKind::Interface { .. } | TypeDeclKind::Store { .. } => None,
    }
}

/// `ty`, which stands in a declaration, with the types that its type parameters stand for.
fn as_used(ty: &Ty, mut reading: Option<&Reading<'_>>) -> Ty {
    let mut ty = ty.clone();
    while let Some(Reading { args, from, .. }) = reading {
        ty = ty.subst_params(args);
        reading = *from;
    }
    ty
}
