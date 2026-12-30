//! Declaration `type_decl` query: record fields, union members + canonical tags, newtype inner
//! type, interface methods, and collection fields.

use std::collections::BTreeMap;

use laros_base::{ItemKey, Name};
use laros_diagnostics::Diagnostic;
use laros_hir::{
    Body, CallArg, Expr, Item, ItemKind, LibraryFunction, Literal, Signature, ValueKind,
};

use crate::library::entry_of_a_collection;
use crate::ty::{Ty, TypeDefId, TypeParamId, print_ty};

use super::DeclDb;
use super::lower_ty::{TyLowerCtx, signature_body_ref};
use super::signature::{FnSig, ItemSignatureKind, ParamSig, TypeParamSig};

/// A field of a `record` or `collection`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldDecl {
    pub name: Name,
    pub ty: Ty,
    pub has_default: bool,
    pub attrs: Vec<Name>,
}

impl FieldDecl {
    /// Its type in an `object`, which gives it type arguments and is what JavaScript calls `this`.
    pub(crate) fn ty_in(&self, object: &Ty) -> Ty {
        let args: &[Ty] = if let Ty::Adt(adt) = object {
            &adt.args
        } else {
            &[]
        };
        self.ty.subst_params(args).subst_self(object)
    }
}

/// A field of a union's named case (`Circle(number radius)`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CaseFieldDecl {
    pub name: Name,
    pub ty: Ty,
    pub attrs: Vec<Name>,
}

/// Kind of a union member (`type User` vs `Circle(number radius)`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UnionMemberKind {
    /// A type case (`type User`, `string`, `List<string>`).
    TypeCase { ty: Ty },
    /// A new case declared on the union (`Free`, `Circle(number radius)`).
    NewCase {
        name: Name,
        fields: Vec<CaseFieldDecl>,
    },
    /// An object of a package's union, which JavaScript tells from the others by the text in one `field`, like `type`.
    /// The case is named from that text, and the text is the member's tag.
    TaggedObject { name: Name, field: Name, ty: Ty },
}

impl UnionMemberKind {
    /// The type of the member, if it's one that has a type of its own.
    #[must_use]
    pub const fn ty(&self) -> Option<&Ty> {
        match self {
            Self::TypeCase { ty } | Self::TaggedObject { ty, .. } => Some(ty),
            Self::NewCase { .. } => None,
        }
    }
}

/// One member of a `union`, with its canonical tag computed once (Language specification → Types → Unions → Type cases).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnionMemberDecl {
    pub kind: UnionMemberKind,
    pub tag: Box<str>,
    pub attrs: Vec<Name>,
}

/// One method signature listed inside an `interface`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InterfaceMethodDecl {
    pub key: ItemKey,
    pub name: Name,
    pub params: Vec<ParamSig>,
    pub return_ty: Ty,
}

/// One value of a `store`: `mut string mode`, or `derived boolean isDark`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StoreValueDecl {
    pub name: Name,
    pub kind: ValueKind,
    pub ty: Ty,
}

/// One function of a `store`, which has no [`ItemKey`]: its body is a part of the store's.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StoreFunctionDecl {
    pub name: Name,
    pub sig: FnSig,
}

/// Position-free, Salsa-free body of a declaration with members (`record`, `union`, `newtype`,
/// `interface`, `collection`, `store`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TypeDeclKind {
    Record {
        type_params: Vec<TypeParamSig>,
        fields: Vec<FieldDecl>,
    },
    Union {
        type_params: Vec<TypeParamSig>,
        members: Vec<UnionMemberDecl>,
    },
    Newtype {
        inner: Ty,
        attrs: Vec<Name>,
    },
    Interface {
        methods: Vec<InterfaceMethodDecl>,
    },
    /// Its own fields, and then those that every entry has: `slug`, `body` and `bodyText`.
    Collection {
        fields: Vec<FieldDecl>,
    },
    /// The block of a store, or that of a component, of which a tag asks what it keeps.
    Store {
        values: Vec<StoreValueDecl>,
        functions: Vec<StoreFunctionDecl>,
    },
    /// A class, an interface or an object type of a package. Its functions that aren't called on a value are
    /// those that the type is called by itself, as a class is: `Stripe(env.stripeKey)`.
    Foreign {
        /// Every type that it extends, those that its parents extend too.
        extends: Vec<TypeDefId>,
        fields: Vec<FieldDecl>,
        functions: Vec<LibraryFunction>,
        /// Whether calling it makes a new object. JavaScript does that with `new`, so no other code can call it.
        is_class: bool,
        /// Whether any other name is a field too, which holds a `JsValue`.
        takes_any_name: bool,
        /// What a `for` over it gives, and what's at a number in it.
        items: Option<Ty>,
    },
}

/// Complete cached result of `type_decl(item)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeDecl {
    pub kind: TypeDeclKind,
    /// [`Item::has_lost_part`]: a field or a case that isn't here may be the lost one.
    pub has_lost_part: bool,
    /// Diagnostics emitted while lowering written types inside fields/members/newtype base.
    pub diagnostics: Vec<Diagnostic>,
}

/// Computes the Salsa-free [`TypeDecl`] for `key` (`None` for non-type items). A store's is
/// [`compute_store_decl`](super::compute_store_decl)'s.
#[must_use]
pub fn compute_type_decl(db: &dyn DeclDb, key: &ItemKey) -> Option<TypeDecl> {
    if !key.kind.is_type() {
        return None;
    }
    let item = db.item(key)?;
    let sig_body = db.signature_body(key);
    let sig_res = db.signature_resolution(key);
    let mut diagnostics = Vec::new();
    let body_ref = signature_body_ref(key);

    let type_params_names = sig_body.type_params.clone();
    let type_params: Vec<TypeParamSig> = type_params_names
        .iter()
        .enumerate()
        .map(|(i, name)| TypeParamSig {
            id: TypeParamId(i as u32),
            name: name.clone(),
            left_open: None,
        })
        .collect();

    let mut ctx = TyLowerCtx {
        db,
        body_ref,
        body: &sig_body,
        resolution: &sig_res,
        type_params: &type_params_names,
        prop: None,
        diagnostics: &mut diagnostics,
    };

    let kind = match key.kind {
        ItemKind::Record => {
            let fields = lower_fields(&item, &mut ctx);
            TypeDeclKind::Record {
                type_params,
                fields,
            }
        }
        ItemKind::Collection => {
            let mut fields = lower_fields(&item, &mut ctx);
            fields.extend(fields_of_every_entry(db));
            TypeDeclKind::Collection { fields }
        }
        ItemKind::Union => {
            let members = lower_union_members(&item, &sig_body, &mut ctx);
            TypeDeclKind::Union {
                type_params,
                members,
            }
        }
        ItemKind::Newtype => {
            let inner = sig_body
                .signature_types
                .declared
                .map_or(Ty::Unknown, |r| ctx.lower(r));
            TypeDeclKind::Newtype {
                inner,
                attrs: item.attrs.clone(),
            }
        }
        ItemKind::Interface => {
            let mut methods = Vec::new();
            for method_item in &item.inner {
                let sig = db.signature(&method_item.key);
                if let ItemSignatureKind::Function(fn_sig) = &sig.kind {
                    methods.push(InterfaceMethodDecl {
                        key: method_item.key.clone(),
                        name: method_item.name.clone(),
                        params: fn_sig.params.clone(),
                        return_ty: fn_sig.return_ty.clone(),
                    });
                }
            }
            TypeDeclKind::Interface { methods }
        }
        ItemKind::Function
        | ItemKind::Component
        | ItemKind::Page
        | ItemKind::Layout
        | ItemKind::Store
        | ItemKind::Impl
        | ItemKind::Tag
        | ItemKind::Session
        | ItemKind::Cookie
        | ItemKind::Metric
        | ItemKind::Config
        | ItemKind::Tokens
        | ItemKind::Theme
        | ItemKind::Test
        | ItemKind::Constant
        | ItemKind::Setup => return None,
    };

    Some(TypeDecl {
        kind,
        has_lost_part: item.has_lost_part,
        diagnostics,
    })
}

fn fields_of_every_entry(db: &dyn DeclDb) -> Vec<FieldDecl> {
    let entry = entry_of_a_collection().and_then(|entry| db.type_decl(&entry.key));
    if let Some(TypeDeclKind::Record { fields, .. }) = entry.as_ref().map(|entry| &entry.kind) {
        fields.clone()
    } else {
        Vec::new()
    }
}

fn lower_fields(item: &Item, ctx: &mut TyLowerCtx<'_>) -> Vec<FieldDecl> {
    let sig_fields = match &item.signature {
        Signature::Record(r) => r.fields.as_slice(),
        Signature::Collection(c) => c.fields.as_slice(),
        Signature::Function(_)
        | Signature::Component(_)
        | Signature::Page(_)
        | Signature::Layout(_)
        | Signature::Store
        | Signature::Union(_)
        | Signature::Newtype
        | Signature::Interface
        | Signature::Impl
        | Signature::Tag { .. }
        | Signature::Session
        | Signature::Cookie
        | Signature::Metric
        | Signature::Config { .. }
        | Signature::Tokens { .. }
        | Signature::Theme { .. }
        | Signature::Test
        | Signature::Constant { .. }
        | Signature::Setup => &[],
    };

    ctx.body
        .fields
        .iter()
        .zip(&ctx.body.signature_types.fields)
        .enumerate()
        .map(|(idx, (&local_id, &ty_ref))| {
            let name = ctx.body.locals[local_id].name.clone();
            let ty = ctx.lower(ty_ref);
            let (has_default, attrs) = sig_fields
                .get(idx)
                .map_or((false, Vec::new()), |f| (f.has_default, f.attrs.clone()));
            FieldDecl {
                name,
                ty,
                has_default,
                attrs,
            }
        })
        .collect()
}

fn lower_union_members(
    item: &Item,
    sig_body: &Body,
    ctx: &mut TyLowerCtx<'_>,
) -> Vec<UnionMemberDecl> {
    let Signature::Union(union_sig) = &item.signature else {
        return Vec::new();
    };

    let pinned = names_in_a_union(sig_body);
    union_sig
        .members
        .iter()
        .zip(&sig_body.signature_types.members)
        .enumerate()
        .map(|(member_idx, (sig_member, types_member))| {
            let pinned_tag = pinned.get(&(member_idx, None)).map(|&tag| tag.into());

            if let Some(ty_ref) = types_member.ty {
                let ty = ctx.lower(ty_ref);
                let tag = pinned_tag.unwrap_or_else(|| print_ty(&ty));
                UnionMemberDecl {
                    kind: UnionMemberKind::TypeCase { ty },
                    tag,
                    attrs: sig_member.attrs.clone(),
                }
            } else {
                let mut fields = Vec::with_capacity(types_member.fields.len());
                for (field_idx, (field_name, field_ty_ref)) in
                    types_member.fields.iter().enumerate()
                {
                    let ty = ctx.lower(*field_ty_ref);
                    let attrs = sig_member
                        .params
                        .as_deref()
                        .and_then(|ps| ps.get(field_idx))
                        .map_or_else(Vec::new, |p| p.attrs.clone());
                    fields.push(CaseFieldDecl {
                        name: field_name.clone(),
                        ty,
                        attrs,
                    });
                }
                let tag = pinned_tag
                    .unwrap_or_else(|| sig_member.name.as_str().to_owned().into_boxed_str());
                UnionMemberDecl {
                    kind: UnionMemberKind::NewCase {
                        name: sig_member.name.clone(),
                        fields,
                    },
                    tag,
                    attrs: sig_member.attrs.clone(),
                }
            }
        })
        .collect()
}

/// The names that `@named` gives in the union of `body`, by the member's position and the field's. A member's own has
/// no field.
pub(super) fn names_in_a_union(body: &Body) -> BTreeMap<(usize, Option<usize>), &str> {
    let mut names = BTreeMap::new();
    for it in &body.signature_entries.union_attr_args {
        if let Some(name) = named(&it.attr, it.args.as_deref(), body) {
            names.entry((it.member, it.field)).or_insert(name);
        }
    }
    names
}

/// The name that the attribute `attr` of `body` gives, if it's `@named("…")`.
pub(super) fn named<'b>(attr: &Name, args: Option<&[CallArg]>, body: &'b Body) -> Option<&'b str> {
    if attr.as_str() == "named"
        && let Some([CallArg { value, .. }]) = args
        && let Expr::Lit(Literal::String(text)) = &body.exprs[*value]
    {
        return Some(text);
    }
    None
}
