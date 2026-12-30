//! All 12 `fits` rules, `join_types`, and type classification helpers
//! (Language specification → Types → Using one type where another is expected;
//! Compiler → 11. Type checking → The fits test, and the conversions it records).

mod equality;
mod impls;
mod labels;
mod parts;
mod text;
mod written;

use laros_base::ItemKind;
use laros_hir::{StdId, StdKind};

use crate::decl::{DeclDb, TypeDeclKind, UnionMemberKind};
use crate::ty::{Prim, Ty, TypeDefId};

pub(crate) use equality::{no_equality, one_of};
pub use impls::{ImplOf, impl_of};
pub use labels::{apply_pii, peel_pii};
pub(crate) use labels::{
    for_a_labeled, holds_label, label_in, method_of_a_labeled, needed_of, with_labeled_answer,
    with_labeled_parts,
};
pub(crate) use parts::Part;
pub use text::{has_text_form, is_text_value};
pub(crate) use written::{KeptAs, WrittenIn, without_json_form, without_text_form};

/// Where a [`fits`] check takes place.
///
/// Rule 9 (implicit wrapping into a union case) applies strictly at [`FitSite::Normal`] (and
/// through `?` via rules 2 and 8). Inside a function type or a package type argument, rule 9 is
/// disabled so no hidden wrapper or item-by-item copy is ever generated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FitSite {
    Normal,
    InsideFunctionType,
    InsidePackageTypeArg,
}

/// Outcome of checking whether `actual` fits where `expected` is wanted.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FitResult {
    /// Fits directly with no generated code.
    Exact,
    /// Fits via rule 9 by wrapping into one or more union type cases (outermost first).
    IntoUnion(Vec<(TypeDefId, usize)>),
    /// Fits via stripping `Owned<T>` to `T` (rule 7).
    Narrowed,
    /// At least one side contains `Unknown` (or an overlapping union); suppress follow-on errors.
    Unknown,
    /// Does not fit.
    Mismatch,
}

impl FitResult {
    /// Returns `true` when the value is accepted (`Exact`, `IntoUnion`, `Narrowed`, or `Unknown`).
    #[must_use]
    pub const fn is_ok(&self) -> bool {
        !matches!(self, Self::Mismatch)
    }

    /// Returns the union-wrapping path (outermost first) if this fit used rule 9.
    #[must_use]
    pub fn conversion_path(&self) -> Option<&[(TypeDefId, usize)]> {
        match self {
            Self::IntoUnion(path) => Some(path),
            Self::Exact | Self::Narrowed | Self::Unknown | Self::Mismatch => None,
        }
    }
}

/// Checks whether a value of type `actual` can be used where `expected` is wanted, applying all
/// 12 Laros `fits` rules.
#[must_use]
pub fn fits(db: &dyn DeclDb, actual: &Ty, expected: &Ty, site: FitSite) -> FitResult {
    let mut visited = Vec::new();
    fits_inner(db, actual, expected, site, &mut visited)
}

fn fits_inner(
    db: &dyn DeclDb,
    actual: &Ty,
    expected: &Ty,
    site: FitSite,
    visited: &mut Vec<TypeDefId>,
) -> FitResult {
    laros_base::maybe_grow(|| {
        if actual.contains_unknown() || expected.contains_unknown() {
            return FitResult::Unknown;
        }

        // Rule 1: identical types.
        if actual == expected {
            return FitResult::Exact;
        }

        // Rule 3: `never` fits any type.
        if matches!(actual, Ty::Never) {
            return FitResult::Exact;
        }

        // Rule 8: `C?` fits `D?` when `C` fits `D`.
        if let (Ty::Nullable(a), Ty::Nullable(b)) = (actual, expected) {
            return fits_inner(db, a, b, site, visited);
        }

        // Rule 2: `A` fits `A?` (and composes with other rules: `A` fits `B?` when `A` fits `B`).
        if let Ty::Nullable(b) = expected {
            return fits_inner(db, actual, b, site, visited);
        }

        // Rule 7: `Owned<B>` fits `B` (and composes downward). Reverse never holds.
        if let Ty::Owned(a) = actual {
            let res = fits_inner(db, a, expected, site, visited);
            return match res {
                FitResult::Exact => FitResult::Narrowed,
                other @ (FitResult::IntoUnion(_)
                | FitResult::Narrowed
                | FitResult::Unknown
                | FitResult::Mismatch) => other,
            };
        }

        // Rule 6: plain `A` fits `Pii<A>` (and composes: `A` fits `Pii<B>` when `A` fits `B`).
        // The label is on all of it, so one inside `A` is no difference.
        if let Ty::Pii(b) = expected {
            return fits_inner(db, &actual.without_labels(), b, site, visited);
        }

        // Rule 4: `Markup` accepts a text value or a `List` of text values.
        if is_std_named(expected, "Markup") && is_markup_text_source(db, actual) {
            return FitResult::Exact;
        }

        // Rule 5: function types with identical parameter types and fitting return (no rule 9),
        // or target returns `void` and actual does not return a `Result`.
        if let (Ty::Fn(a), Ty::Fn(b)) = (actual, expected) {
            if a.params.len() != b.params.len() || a.params != b.params {
                return FitResult::Mismatch;
            }
            if matches!(b.ret, Ty::Void) && !is_result_ty(&a.ret) {
                return FitResult::Exact;
            }
            let ret_fit = fits_inner(db, &a.ret, &b.ret, FitSite::InsideFunctionType, visited);
            return if ret_fit.is_ok() {
                if matches!(ret_fit, FitResult::Unknown) {
                    FitResult::Unknown
                } else {
                    FitResult::Exact
                }
            } else {
                FitResult::Mismatch
            };
        }

        // Rule 9 for `Currency`, the union of all currencies, which no file declares.
        if let (Ty::Adt(one), Ty::Adt(all)) = (actual, expected)
            && let TypeDefId::Currency(currency) = one.def
            && all.def.is_std(StdId::CURRENCY)
            && site == FitSite::Normal
        {
            return FitResult::IntoUnion(vec![(all.def.clone(), currency.index())]);
        }

        // Rule 10: `Money<C>` fits `Money<Currency>`.
        if is_money_specific_to_any(actual, expected) {
            return FitResult::Exact;
        }

        // Rule 12: `Money` covariance strictly through `{List, Set, Map, Result, Async}`.
        if fits_money_covariant(actual, expected) {
            return FitResult::Exact;
        }

        // Rule 11, a package's class where its parent is expected, isn't here yet: no saved file says a parent.

        // Rule 9: `expected` is a union and `actual` fits one of its type-case members.
        if site == FitSite::Normal
            && let Ty::Adt(expected_adt) = expected
            && let Some(expected_key) = expected_adt.def.key()
            && expected_key.kind == ItemKind::Union
            && !visited.contains(&expected_adt.def)
            && let Some(decl) = db.type_decl(expected_key)
            && let TypeDeclKind::Union { members, .. } = &decl.kind
        {
            visited.push(expected_adt.def.clone());
            let mut matched: Option<(usize, Vec<(TypeDefId, usize)>)> = None;
            let mut ambiguous = false;

            for (idx, member) in members.iter().enumerate() {
                let UnionMemberKind::TypeCase { ty: member_ty } = &member.kind else {
                    continue;
                };
                let instantiated = member_ty.subst_params(&expected_adt.args);
                match fits_inner(db, actual, &instantiated, FitSite::Normal, visited) {
                    FitResult::Exact | FitResult::Narrowed => {
                        if matched.is_some() {
                            ambiguous = true;
                            break;
                        }
                        matched = Some((idx, Vec::new()));
                    }
                    FitResult::IntoUnion(sub_path) => {
                        if matched.is_some() {
                            ambiguous = true;
                            break;
                        }
                        matched = Some((idx, sub_path));
                    }
                    FitResult::Unknown => {
                        visited.pop();
                        return FitResult::Unknown;
                    }
                    FitResult::Mismatch => {}
                }
            }

            visited.pop();
            if ambiguous {
                return FitResult::Unknown;
            }
            if let Some((idx, mut sub_path)) = matched {
                let mut path = Vec::with_capacity(1 + sub_path.len());
                path.push((expected_adt.def.clone(), idx));
                path.append(&mut sub_path);
                return FitResult::IntoUnion(path);
            }
        }

        FitResult::Mismatch
    })
}

/// Whether an `actual` is written for JavaScript, or decoded from it, where an `expected` is: one of the two is a
/// `JsValue`, or a list or a set of them, also behind a `?` (API reference → 7.3 → `JsValue`). Only a place that
/// `takes_labels` takes what holds a `Pii`; one is always read into a type that has it. None takes a `Password`.
#[must_use]
pub(crate) fn crosses(db: &dyn DeclDb, actual: &Ty, expected: &Ty, takes_labels: bool) -> bool {
    laros_base::maybe_grow(|| match (actual, expected) {
        (Ty::JsValue, Ty::JsValue | Ty::Void) | (Ty::Void | Ty::Never, _) => false,
        (Ty::JsValue, _) => true,
        (_, Ty::JsValue) => {
            !actual.any_node(&|part| is_std_named(part, "Password"))
                && (takes_labels || !holds_label(db, actual))
        }
        (Ty::Nullable(actual), Ty::Nullable(expected)) => {
            crosses(db, actual, expected, takes_labels)
        }
        (_, Ty::Nullable(expected)) => crosses(db, actual, expected, takes_labels),
        (Ty::Adt(from), Ty::Adt(to)) if from.def == to.def => {
            let holds_values = ["List", "Set", "Map", "Result"];
            let mut args = from.args.iter().zip(&to.args);
            holds_values.iter().any(|name| from.def.is_std_named(name))
                && from.args != to.args
                && args.all(|(from, to)| from == to || crosses(db, from, to, takes_labels))
        }
        _ => false,
    })
}

/// Computes the common type among `tys` by selecting the unique type among them that every other
/// type fits (Language specification → Types → The expected type, rule 3).
///
/// Order-independent: never invents a union that the expressions happen to share. Returns
/// `Err((first, second))` when no single element type accepts all others.
pub fn join_types(db: &dyn DeclDb, tys: &[Ty], site: FitSite) -> Result<Ty, (Ty, Ty)> {
    let mut non_never: Vec<&Ty> = Vec::with_capacity(tys.len());
    for ty in tys {
        if ty.contains_unknown() {
            return Ok(Ty::Unknown);
        }
        if !matches!(ty, Ty::Never) {
            non_never.push(ty);
        }
    }
    if non_never.is_empty() {
        return Ok(Ty::Never);
    }

    for &candidate in &non_never {
        if non_never
            .iter()
            .all(|&other| fits(db, other, candidate, site).is_ok())
        {
            return Ok(candidate.clone());
        }
    }

    let first = non_never[0].clone();
    let second = non_never
        .iter()
        .skip(1)
        .find(|&&other| *other != first)
        .copied()
        .cloned()
        .unwrap_or_else(|| first.clone());
    Err((first, second))
}

/// Returns `true` if `def` is one of the five `Money`-covariant containers (rule 12):
/// `List`, `Set`, `Map`, `Result`, or `Async`.
#[must_use]
pub fn is_money_covariant_container(def: &TypeDefId) -> bool {
    matches!(
        def,
        TypeDefId::Std(id)
            if matches!(id.name(), "List" | "Set" | "Map" | "Result" | "Async")
    )
}

/// Returns `true` if `actual` fits `expected` purely via rule 1, rule 10, rule 12, or `?`.
fn fits_money_covariant(actual: &Ty, expected: &Ty) -> bool {
    laros_base::maybe_grow(|| {
        if actual == expected {
            return true;
        }
        if is_money_specific_to_any(actual, expected) {
            return true;
        }
        if let (Ty::Nullable(a), Ty::Nullable(b)) = (actual, expected) {
            return fits_money_covariant(a, b);
        }
        if let (Ty::Adt(a), Ty::Adt(b)) = (actual, expected)
            && a.def == b.def
            && is_money_covariant_container(&a.def)
            && a.args.len() == b.args.len()
        {
            return a
                .args
                .iter()
                .zip(b.args.iter())
                .all(|(x, y)| fits_money_covariant(x, y));
        }
        false
    })
}

/// Returns `true` if `actual` is `Money<SpecificCurrency>` and `expected` is `Money<Currency>`.
fn is_money_specific_to_any(actual: &Ty, expected: &Ty) -> bool {
    let (Ty::Adt(a), Ty::Adt(b)) = (actual, expected) else {
        return false;
    };
    a.def.is_std(StdId::MONEY)
        && b.def.is_std(StdId::MONEY)
        && a.args.len() == 1
        && b.args.len() == 1
        && matches!(&a.args[0], Ty::Adt(c) if matches!(c.def, TypeDefId::Currency(_)))
        && matches!(&b.args[0], Ty::Adt(c) if c.def.is_std_named("Currency"))
}

fn is_markup_text_source(db: &dyn DeclDb, ty: &Ty) -> bool {
    if is_text_value(db, ty) {
        return true;
    }
    if let Ty::Adt(adt) = ty
        && adt.def.is_std_named("List")
        && adt.args.len() == 1
    {
        return is_text_value(db, &adt.args[0]);
    }
    false
}

/// Returns `true` if `ty` is `Adt(Std(id), _)`.
#[must_use]
pub fn is_std(ty: &Ty, id: StdId) -> bool {
    matches!(ty, Ty::Adt(adt) if adt.def.is_std(id))
}

/// Returns `true` if `ty` is a built-in nominal type with declared name `name`.
#[must_use]
pub fn is_std_named(ty: &Ty, name: &str) -> bool {
    matches!(ty, Ty::Adt(adt) if adt.def.is_std_named(name))
}

/// Constructs a built-in nominal type by declared name (`"List"`, `"Result"`, `"Markup"`, ...).
#[must_use]
pub fn std_adt_named(name: &str, args: impl Into<Box<[Ty]>>) -> Ty {
    let id = StdId::of(name, StdKind::Type).or_else(|| StdId::of(name, StdKind::Api));
    id.map_or(Ty::Unknown, |id| Ty::std_adt(id, args))
}

/// Returns `true` if `ty` is a `Result<T, E>` type.
#[must_use]
pub fn is_result_ty(ty: &Ty) -> bool {
    is_std_named(ty, "Result")
}

/// Returns `Some((ok, err))` if `ty` is `Result<T, E>`.
#[must_use]
pub fn as_result_ty(ty: &Ty) -> Option<(&Ty, &Ty)> {
    if let Ty::Adt(adt) = ty
        && adt.def.is_std_named("Result")
        && adt.args.len() == 2
    {
        Some((&adt.args[0], &adt.args[1]))
    } else {
        None
    }
}

/// Returns `Some(inner)` if `ty` is `List<T>`.
#[must_use]
pub fn as_list_ty(ty: &Ty) -> Option<&Ty> {
    if let Ty::Adt(adt) = ty
        && adt.def.is_std_named("List")
        && adt.args.len() == 1
    {
        Some(&adt.args[0])
    } else {
        None
    }
}

/// The chunk and the error of a `Stream<C, E>`.
#[must_use]
pub(crate) fn as_stream_ty(ty: &Ty) -> Option<(&Ty, &Ty)> {
    if let Ty::Adt(adt) = ty
        && adt.def.is_std_named("Stream")
        && let [chunk, error] = &adt.args[..]
    {
        Some((chunk, error))
    } else {
        None
    }
}

/// Returns `Some(inner)` if `ty` is `Async<T, E, S>`.
#[must_use]
pub fn as_async_ty(ty: &Ty) -> Option<&Ty> {
    if let Ty::Adt(adt) = ty
        && adt.def.is_std_named("Async")
        && !adt.args.is_empty()
    {
        Some(&adt.args[0])
    } else {
        None
    }
}

/// The `T` of a `Field<T>`, one field of a form or a draft.
#[must_use]
pub fn as_field_ty(ty: &Ty) -> Option<&Ty> {
    if let Ty::Adt(adt) = ty
        && adt.def.is_std_named("Field")
        && let [of] = &adt.args[..]
    {
        Some(of)
    } else {
        None
    }
}

/// What reading a `Field<of>` gives: its value, or `null` where the field may be empty and `of` has no value for
/// that. A text, a password, a checkbox and a list have one (API reference → Forms, "A form's members").
#[must_use]
pub(crate) fn value_of_field(of: &Ty) -> Ty {
    let value = peel_pii(of).0;
    let has_empty_value = if let Ty::Adt(adt) = value {
        let names = ["Password", "Set", "List"];
        names.iter().any(|name| adt.def.is_std_named(name))
    } else {
        matches!(value, Ty::Prim(Prim::String | Prim::Boolean))
    };
    if has_empty_value {
        of.clone()
    } else {
        Ty::nullable(of.clone())
    }
}

/// Whether one of the two types can be used where the other is expected, as a comparison asks.
#[must_use]
pub fn fit_each_other(db: &dyn DeclDb, left: &Ty, right: &Ty) -> bool {
    if left.contains_unknown() || right.contains_unknown() {
        return true;
    }
    fits(db, left, right, FitSite::Normal).is_ok() || fits(db, right, left, FitSite::Normal).is_ok()
}
