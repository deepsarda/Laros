//! What fills the `@owner` of a tag, which only the caller's own may do (Security → Owners → The check).

use laros_base::{ItemKey, Name};
use laros_diagnostics::{Diagnostic, messages::A004};
use laros_hir::{Body, BodyResolution, Expr, ExprId, Item, Resolution};

use crate::ty::{Ty, print_ty};

use super::DeclDb;
use super::callers::is_reached_by_a_request;
use super::signature::{FnSig, ItemSignature, ItemSignatureKind};
use super::type_decl::TypeDeclKind;
use super::written::at_type;

/// A parameter of a function that fills the `@owner` of a tag, as `owner` does in `@reads(Todos(owner: owner))`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OwnerSlot {
    /// The parameter's position.
    pub param: usize,
    /// The way from it to what fills the owner: `owner` of `Todos(owner: todo.owner)`.
    pub fields: Vec<Name>,
}

/// What fills an owner in the marks of a function, whose signature is `written`.
pub(super) fn owner_slots(
    db: &dyn DeclDb,
    written: &Body,
    names: &BodyResolution,
) -> Vec<OwnerSlot> {
    let marks = written.signature_entries.attr_args.iter();
    let marks = marks.filter(|mark| matches!(mark.attr.as_str(), "reads" | "writes"));
    let tags = marks.flat_map(|mark| mark.args.iter().flatten());
    let slots = tags.filter_map(|tag| {
        let Expr::Call { callee, args, .. } = &written.exprs[tag.value] else {
            return None;
        };
        let Some(Resolution::Item(tag)) = names.expr_resolutions.get(*callee) else {
            return None;
        };
        let (at, name) = owner_of(db, tag)?;
        let mut args = args.iter().enumerate();
        let fills = |(place, name_of_arg): (usize, Option<&Name>)| {
            name_of_arg.map_or(place == at, |it| *it == name)
        };
        let (_, owner) = args.find(|(place, arg)| fills((*place, arg.name.as_ref())))?;
        slot_of(written, names, owner.value)
    });
    let mut slots: Vec<OwnerSlot> = slots.collect();
    slots.dedup();
    slots
}

/// The position and the name of the `@owner` of a `tag`.
fn owner_of(db: &dyn DeclDb, tag: &ItemKey) -> Option<(usize, Name)> {
    let signature = db.signature(tag);
    let ItemSignatureKind::Tag { params } = &signature.kind else {
        return None;
    };
    let written = db.signature_body(tag);
    let mut marks = written.signature_entries.param_attr_args.iter();
    let mark = marks.find(|mark| mark.attr.as_str() == "owner")?;
    let at = (written.params.iter()).position(|param| *param == mark.member)?;
    Some((at, params.get(at)?.name.clone()))
}

/// The parameter, or the field of one, that `value` is. `None` for what's no claim of the caller, like `Viewer.userId`.
fn slot_of(written: &Body, names: &BodyResolution, value: ExprId) -> Option<OwnerSlot> {
    let mut fields = Vec::new();
    let mut at = value;
    while let Expr::Field { base, name, .. } = &written.exprs[at] {
        fields.push(name.clone());
        at = *base;
    }
    fields.reverse();
    let Some(Resolution::Local(local)) = names.expr_resolutions.get(at) else {
        return None;
    };
    let param = written.params.iter().position(|param| param == local)?;
    Some(OwnerSlot { param, fields })
}

/// What a function reads to get a value of the caller's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnValue {
    /// `Viewer`.
    pub provided: String,
    /// `Viewer.userId`.
    pub field: String,
    /// Whether the function has a clause for it already.
    pub is_there: bool,
}

/// Where a function with this `signature` finds a `ty` that's the caller's own: in what its clauses name, or else in what
/// `@identity` gives.
#[must_use]
pub fn own_value(db: &dyn DeclDb, signature: &ItemSignature, ty: &Ty) -> OwnValue {
    let signed_in = db.signed_in();
    let (requires, uses) = signature.requires_and_uses();
    let named = requires.iter().chain(uses);
    let named = named.filter(|value| signed_in.for_a_guest(value).is_some());
    let named = named.map(|value| (value, true));
    let mut values = named.chain(signed_in.identity.iter().map(|value| (value, false)));
    let found = values.find_map(|(value, is_there)| {
        let Ty::Adt(value) = value.behind_null() else {
            return None;
        };
        let record = db.type_decl(value.def.key()?)?;
        let TypeDeclKind::Record { fields, .. } = &record.kind else {
            return None;
        };
        let field = fields.iter().find(|field| field.ty == *ty)?;
        let provided = value.def.name().to_owned();
        Some(OwnValue {
            field: format!("{provided}.{}", field.name),
            provided,
            is_there,
        })
    });
    found.unwrap_or_else(|| OwnValue {
        provided: "Viewer".to_owned(),
        field: "Viewer.userId".to_owned(),
        is_there: false,
    })
}

/// Reports an `Owned<T>` in the first line of a function that a request reaches: whoever sends that knows nothing of owners.
pub(super) fn check_owned_from_outside(
    db: &dyn DeclDb,
    item: &Item,
    function: &FnSig,
    written: &Body,
    out: &mut Vec<Diagnostic>,
) {
    let Some(name) = item.key.name.ident() else {
        return;
    };
    if !is_reached_by_a_request(item, function.runs) {
        return;
    }
    let types = &written.signature_types;
    let params = function.params.iter().map(|it| &it.ty).zip(&types.params);
    let mut all = params.chain(std::iter::once(&function.return_ty).zip(&types.returns));
    let found = all.find(|(ty, _)| matches!(ty.behind_null(), Ty::Owned(_)));
    if let Some((owned, at)) = found {
        let plain = owned.without_owner();
        let own = own_value(db, &db.signature(&item.key), plain.behind_null());
        let error = A004::Outside {
            function: name.clone(),
            plain: &*print_ty(&plain),
            ty: &*print_ty(plain.behind_null()),
            own: own.field,
        };
        out.push(at_type(&item.key, error.into(), *at));
    }
}
