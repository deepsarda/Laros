//! What `==` can't compare in a type (Language specification → Expressions → Comparison and equality,
//! rules 4 and 5).

use crate::decl::DeclDb;
use crate::ty::{Ty, TypeDefId};

use super::is_std_named;
use super::parts::{Part, first_part};

/// What can't be compared in values of the type `ty`, the first in the order in which it's written.
pub(crate) fn no_equality(db: &dyn DeclDb, ty: &Ty) -> Option<Part> {
    first_part(
        db,
        ty,
        &|def| matches!(def, TypeDefId::Std(id) if !id.has_equality()),
    )
}

impl Part {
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
