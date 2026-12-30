//! What two members of one declaration can't share: a value that fits both members of a union, the name that two
//! members or two fields have outside the code, and the name of an interface's functions (Language specification →
//! Types → What can be a member, rule 1; Type cases, rule 2; A field's name outside the code, rule 3). And the checks
//! in front of a field, each of which goes on some types only.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::messages::{T006, T015, T034};
use laros_diagnostics::{Anchor, Arg, BodyNode, Diagnostic, ItemPart, Message};
use laros_hir::{Body, types_beside};

use crate::fits::without_wrappers;
use crate::ty::{Ty, TypeDefId, print_ty};

use super::DeclDb;
use super::lower_ty::signature_body_ref;
use super::overlap::{all_that_fit, fits_the_other};
use super::type_decl::{
    InterfaceMethodDecl, TypeDeclKind, UnionMemberDecl, UnionMemberKind, named, names_in_a_union,
};

pub(super) fn check_members(db: &dyn DeclDb, key: &ItemKey, out: &mut Vec<Diagnostic>) {
    let Some(decl) = db.type_decl(key) else {
        return;
    };
    let mut check = Members { db, key, out };
    match &decl.kind {
        TypeDeclKind::Union { members, .. } => {
            check.union_members(members);
            check.fields_of_cases(members, &db.signature_body(key));
        }
        TypeDeclKind::Record { fields, .. } | TypeDeclKind::Collection { fields } => {
            check.fields(&db.signature_body(key));
            for (n, field) in (0..).zip(fields) {
                check.checks(&field.attrs, &field.ty, ItemPart::Field(n));
            }
        }
        TypeDeclKind::Interface { methods } => check.functions(methods),
        TypeDeclKind::Newtype { inner, attrs } => check.checks(attrs, inner, ItemPart::Name),
        TypeDeclKind::Store { .. } | TypeDeclKind::Foreign { .. } => {}
    }
}

struct Members<'a> {
    db: &'a dyn DeclDb,
    key: &'a ItemKey,
    out: &'a mut Vec<Diagnostic>,
}

impl Members<'_> {
    fn name(&self) -> String {
        self.key
            .name
            .ident()
            .map(ToString::to_string)
            .unwrap_or_default()
    }

    fn report(&mut self, message: impl Into<Message>, part: ItemPart) {
        let item = self.key.clone();
        self.out
            .push(Diagnostic::new(message, Anchor::Item { item, part }));
    }

    fn union_members(&mut self, members: &[UnionMemberDecl]) {
        let types = self.db.signature_body(self.key);
        let mut earlier = Earlier::default();
        for (n, member) in members.iter().enumerate() {
            let one_tag = earlier.with_the_tag_of(member);
            let both_fit = match &member.kind {
                UnionMemberKind::TypeCase { ty } if !is_open(ty) => earlier.fits_with(self.db, ty),
                UnionMemberKind::TypeCase { .. }
                | UnionMemberKind::NewCase { .. }
                | UnionMemberKind::TaggedObject { .. } => None,
            };
            earlier.add(self.db, n, member);
            // The first of them counts, and of two at one member, what the values say.
            let clash: Message = match both_fit {
                Some((at, [ty, first, second])) if one_tag.is_none_or(|other| at <= other) => {
                    let union = self.name();
                    let [ty, first, second] = [ty, first, second].map(|ty| Arg::Ty(print_ty(&ty)));
                    T034::FitsBoth {
                        ty,
                        union,
                        first,
                        second,
                    }
                    .into()
                }
                _ if one_tag.is_some() => {
                    let (union, tag) = (self.name(), member.tag.to_string());
                    T034::SameTag { union, tag }.into()
                }
                _ => continue,
            };
            let written = types.signature_types.members.get(n).and_then(|it| it.ty);
            if let Some(ty) = written {
                let body = signature_body_ref(self.key);
                let node = BodyNode::Type(ty.into_raw());
                self.out
                    .push(Diagnostic::new(clash, Anchor::Body { body, node }));
            } else {
                self.report(clash, ItemPart::Member(n as u32));
            }
        }
    }

    fn fields(&mut self, body: &Body) {
        let mut pinned = BTreeMap::new();
        for it in &body.signature_entries.field_attr_args {
            if let Some(name) = named(&it.attr, it.args.as_deref(), body) {
                pinned.entry(it.member).or_insert(name);
            }
        }
        let fields = body.fields.iter();
        let fields: Vec<_> = fields
            .map(|local| {
                let name = body.locals[*local].name.as_str();
                (name, pinned.get(local).copied())
            })
            .collect();
        self.outside_names(&self.name(), &fields, ItemPart::Field);
    }

    fn fields_of_cases(&mut self, members: &[UnionMemberDecl], body: &Body) {
        let pinned = names_in_a_union(body);
        let written = body.signature_types.members.iter();
        for (member, (declared, case)) in members.iter().zip(written).enumerate() {
            let UnionMemberKind::NewCase {
                name: owner,
                fields: declared,
            } = &declared.kind
            else {
                continue;
            };
            let fields = case.fields.iter().enumerate();
            let fields: Vec<_> = fields
                .map(|(n, (name, _))| (name.as_str(), pinned.get(&(member, Some(n))).copied()))
                .collect();
            let member = member as u32;
            let part = |field| ItemPart::MemberField { member, field };
            self.outside_names(owner.as_str(), &fields, part);
            for (n, field) in (0..).zip(declared) {
                self.checks(&field.attrs, &field.ty, part(n));
            }
        }
    }

    /// Reports each of `fields`, a name and the one that `@named` gives it, that has the outside name of an earlier
    /// one. Two of one name in the code have their own error (`F005`).
    fn outside_names(
        &mut self,
        owner: &str,
        fields: &[(&str, Option<&str>)],
        part: impl Fn(u32) -> ItemPart,
    ) {
        let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
        for (n, &(name, pinned)) in (0..).zip(fields) {
            let outside = pinned.unwrap_or(name);
            match seen.get(outside) {
                Some(&first) if first != name => {
                    let (r#type, name) = (owner.to_owned(), outside.to_owned());
                    self.report(T034::SameFieldName { r#type, name }, part(n));
                }
                Some(_) => {}
                None => {
                    seen.insert(outside, name);
                }
            }
        }
    }

    /// Reports each of `attrs`, which stand in front of a `ty` at `part`, that checks values of another type (API
    /// reference → 11.1 Forms, Field checks).
    fn checks(&mut self, attrs: &[Name], ty: &Ty, part: ItemPart) {
        let is_newtype = part == ItemPart::Name;
        let place = if is_newtype { "Newtypes" } else { "Fields" };
        for attr in attrs {
            let held = without_wrappers(self.db, ty);
            let found = print_ty(&held);
            if !is_open(&held)
                && let Some(types) = types_beside(attr, place, &found)
            {
                let (name, found) = (attr.clone(), Arg::Ty(found));
                self.report(T015::CheckOfAnotherType { name, found, types }, part);
            }
        }
    }

    fn functions(&mut self, functions: &[InterfaceMethodDecl]) {
        debug_assert_eq!(self.key.kind, ItemKind::Interface);
        let mut seen = BTreeSet::new();
        for function in functions {
            if function.name.is_missing() || seen.insert(&function.name) {
                continue;
            }
            let (interface, name) = (self.name(), function.name.clone());
            let at = Anchor::Item {
                item: function.key.clone(),
                part: ItemPart::Name,
            };
            self.out
                .push(Diagnostic::new(T006::InInterface { interface, name }, at));
        }
    }
}

/// What a type parameter stands for shows where the union is used.
fn is_open(ty: &Ty) -> bool {
    ty.contains_unknown() || ty.contains_param()
}

/// The members of a union in front of one, by what that one can clash with. A long union would take time quadratic in
/// its length if each were compared with every other.
#[derive(Default)]
struct Earlier<'a> {
    /// The first member with each tag, of each kind.
    tags: BTreeMap<(&'a str, TagOf), usize>,
    /// What fits the members that are types ([`all_that_fit`]), by [`takes_only_its_own`]: each with its member.
    types: BTreeMap<Option<TypeDefId>, Vec<(usize, &'a Ty, Ty)>>,
}

impl<'a> Earlier<'a> {
    fn add(&mut self, db: &dyn DeclDb, at: usize, member: &'a UnionMemberDecl) {
        if let Some(of) = TagOf::member(member) {
            self.tags.entry((&member.tag, of)).or_insert(at);
        }
        if let UnionMemberKind::TypeCase { ty } = &member.kind
            && !is_open(ty)
        {
            for fits_it in all_that_fit(db, ty) {
                let of_one = takes_only_its_own(&fits_it).cloned();
                self.types
                    .entry(of_one)
                    .or_default()
                    .push((at, ty, fits_it));
            }
        }
    }

    /// The first member whose tag is that of `member`, unless that has its own error.
    fn with_the_tag_of(&self, member: &UnionMemberDecl) -> Option<usize> {
        let others = TagOf::member(member)?.never_beside().iter();
        others
            .filter_map(|&of| self.tags.get(&(&*member.tag, of)).copied())
            .min()
    }

    /// The first member that some value fits as well as `ty`: the type of the value, and both members.
    fn fits_with(&self, db: &dyn DeclDb, ty: &Ty) -> Option<(usize, [Ty; 3])> {
        let mut first: Option<(usize, [Ty; 3])> = None;
        for fits_it in all_that_fit(db, ty) {
            let of_one = takes_only_its_own(&fits_it);
            let candidates: Vec<_> = if of_one.is_some() {
                let may_fit = [of_one.cloned(), None].into_iter();
                may_fit.filter_map(|of| self.types.get(&of)).collect()
            } else {
                self.types.values().collect()
            };
            for (at, member, other) in candidates.into_iter().flatten() {
                if first.as_ref().is_some_and(|found| found.0 <= *at) {
                    continue;
                }
                if let Some(value) = fits_the_other(db, other, &fits_it) {
                    first = Some((*at, [value.clone(), (*member).clone(), ty.clone()]));
                }
            }
        }
        first
    }
}

/// The declaration of a type that takes no value but its own, so two of them never fit each other: a record, a
/// newtype. A union takes what one of its members does, and a type like `Markup` or `string?` takes others too.
fn takes_only_its_own(ty: &Ty) -> Option<&TypeDefId> {
    let Ty::Adt(adt) = ty else { return None };
    let is_one = matches!(&adt.def, TypeDefId::Item(key) if key.kind != ItemKind::Union);
    is_one.then_some(&adt.def)
}

/// Where a member has its tag from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum TagOf {
    /// `@named("…")`.
    Attribute,
    /// The name of a case.
    Case,
    /// The type that the member is.
    Type,
}

impl TagOf {
    /// `None` for a type whose own tag isn't known.
    fn member(member: &UnionMemberDecl) -> Option<Self> {
        if member.attrs.iter().any(|attr| attr.as_str() == "named") {
            return Some(Self::Attribute);
        }
        match &member.kind {
            UnionMemberKind::NewCase { .. } | UnionMemberKind::TaggedObject { .. } => {
                Some(Self::Case)
            }
            UnionMemberKind::TypeCase { ty } => (!is_open(ty)).then_some(Self::Type),
        }
    }

    /// Those whose tag this one can't have. A case with the name of another member has its own error (`F005`).
    const fn never_beside(self) -> &'static [Self] {
        match self {
            Self::Attribute => &[Self::Attribute, Self::Case, Self::Type],
            Self::Case => &[Self::Attribute],
            Self::Type => &[Self::Attribute, Self::Type],
        }
    }
}
