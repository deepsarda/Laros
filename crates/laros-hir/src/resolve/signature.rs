//! Signatures: the types one writes, and its defaults (Front end → Scopes inside a body, last
//! paragraphs; Declarations → Scope, rules 6 and 7). A declaration's stand in its signature
//! body; a nested function's, in the body around it, and go through the same code here.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::{Arg, BodyPart, BodyRef, Code, NoteId, nearest_name};

use crate::body::{
    Body, ClauseTypes, ExprId, InnerBodyId, LocalId, LocalOrigin, TypeRef, TypeRefId,
};
use crate::declared::declared_in;
use crate::file_kind::FileKind;
use crate::item_tree::{ItemKey, ItemKind};
use crate::scope::{FileScope, ProjectNames};

use super::ctx::ResolveCtx;
use super::{BodyResolution, Resolution, ResolveAnchor};

/// Resolves a signature [`Body`] like [`resolve_signature_body_in_project`], leaving what the
/// rest of the project settles unresolved.
#[must_use]
pub fn resolve_signature_body(
    item: &ItemKey,
    file_kind: FileKind,
    body: &Body,
    file_scope: &FileScope,
) -> BodyResolution {
    resolve(item, file_kind, body, file_scope, None)
}

/// Resolves a signature [`Body`]: every type the signature writes, once (Compiler → 10. The
/// front end → Bodies), with `F005` for a field declared twice and `F038` for a `where` name
/// that is no type parameter; then the arguments of every attribute in it, and its parameters'
/// and fields' defaults, with the order rules for defaults (Scope, rules 6 and 7).
#[must_use]
pub fn resolve_signature_body_in_project(
    item: &ItemKey,
    file_kind: FileKind,
    body: &Body,
    file_scope: &FileScope,
    project: &dyn ProjectNames,
) -> BodyResolution {
    resolve(item, file_kind, body, file_scope, Some(project))
}

fn resolve(
    item: &ItemKey,
    file_kind: FileKind,
    body: &Body,
    file_scope: &FileScope,
    project: Option<&dyn ProjectNames>,
) -> BodyResolution {
    let at = BodyRef {
        item: item.clone(),
        part: BodyPart::Signature,
    };
    let entries = &body.signature_entries;
    let mut ctx = ResolveCtx::new(at, body, file_scope, file_kind, project);
    ctx.with_type_params(&body.type_params, |ctx| {
        ctx.resolve_signature_types(item.kind);
        ctx.seeing_parameters(&body.params, |ctx| {
            ctx.resolve_attributes(&entries.attr_args);
            for entry in &entries.param_attr_args {
                ctx.resolve_attribute(&entry.attr, &entry.args);
            }
        });
        // Fields, a union's members and `env` entries aren't names in scope, so the arguments
        // of their attributes see the file's scope only.
        for entry in &entries.field_attr_args {
            ctx.resolve_attribute(&entry.attr, &entry.args);
        }
        for entry in &entries.union_attr_args {
            ctx.resolve_attribute(&entry.attr, &entry.args);
        }
        for entry in &entries.env_attr_args {
            ctx.resolve_attribute(&entry.attr, &entry.args);
        }
        ctx.resolve_defaults(&body.params, &entries.param_defaults);
        ctx.resolve_defaults(&body.fields, &entries.field_defaults);
    });
    ctx.out
}

impl ResolveCtx<'_> {
    /// Every type the signature of a `kind` writes, in written order, each field's type with
    /// `F005` when the field's name is taken by an earlier one.
    fn resolve_signature_types(&mut self, kind: ItemKind) {
        let body = self.body;
        let types = &body.signature_types;
        for &ty in types.returns.iter().chain(&types.params) {
            self.resolve_type_ref(ty);
        }
        // Only a function can have a `where` clause (Types → Generics, rule 2).
        let constrainable = (kind == ItemKind::Function).then_some(body.type_params.as_slice());
        self.resolve_clauses(&types.clauses, constrainable);
        let mut seen: BTreeMap<Name, LocalId> = BTreeMap::new();
        for (&local, &ty) in body.fields.iter().zip(&types.fields) {
            self.resolve_type_ref(ty);
            let name = body.locals[local].name.clone();
            if name.is_missing() {
                continue;
            }
            if let Some(&first) = seen.get(&name) {
                let args = vec![Arg::Name(name), self.local_declared(first)];
                self.report(Code::F005, ResolveAnchor::Local(local), args);
            } else {
                seen.insert(name, local);
            }
        }
        let after_fields = types
            .members
            .iter()
            .flat_map(|member| {
                member
                    .ty
                    .iter()
                    .chain(member.fields.iter().map(|(_, ty)| ty))
            })
            .chain(&types.interface)
            .chain(&types.declared)
            .chain(&types.env);
        for &ty in after_fields {
            self.resolve_type_ref(ty);
        }
    }

    /// The types clauses write, and the names their `where`s constrain. `own` is the type
    /// parameters of the function the clauses are on; on a declaration that can't have a
    /// `where`, it's `None`, and the names constrain nothing.
    pub(super) fn resolve_clauses(&mut self, clauses: &[ClauseTypes], own: Option<&[Name]>) {
        for clause in clauses {
            if let Some(own) = own {
                for &constrained in &clause.names {
                    self.resolve_constrained(constrained, own);
                }
            }
            for &ty in &clause.types {
                self.resolve_type_ref(ty);
            }
        }
    }

    /// The name before `is` in a `where` clause is one of the function's `own` type parameters
    /// (Types → Generics, rule 2): not a type in scope, nor a type parameter of a function
    /// around it. While one of its own lost its name to an error, or the name is one refused
    /// around it ([`Body::refused_names`]), that error is the one.
    fn resolve_constrained(&mut self, constrained: TypeRefId, own: &[Name]) {
        let TypeRef::Named { path, .. } = &self.body.types[constrained] else {
            return;
        };
        let Some(name) = path.segments.first() else {
            return;
        };
        let resolution = if own.contains(name) {
            Resolution::TypeParam(name.clone())
        } else {
            let mut others = own.iter().chain(&self.body.refused_names);
            let has_its_error = others.any(|other| other.is_missing() || other == name);
            if !name.is_missing() && !has_its_error {
                let mut args = vec![Arg::Name(name.clone())];
                let near = nearest_name(name.as_str(), own.iter().map(Name::as_str));
                args.extend(near.map(|near| Arg::Name(Name::new(near))));
                self.report(Code::F038, ResolveAnchor::TypeRef(constrained), args);
            }
            Resolution::Unknown
        };
        self.out.type_resolutions.insert(constrained, resolution);
    }

    /// Reports `F005` at each type parameter of the function `function`, declared inside this
    /// body, that an earlier one is (Declarations → Scope, rule 3).
    pub(super) fn check_type_params(&mut self, function: InnerBodyId) {
        let inner = &self.body.inner[function];
        let mut first: BTreeMap<&Name, u32> = BTreeMap::new();
        for (n, name) in (0..).zip(&inner.type_params) {
            let at = |param| ResolveAnchor::TypeParam { function, param };
            if let Some(&first) = first.get(name) {
                let declared = declared_in(
                    NoteId::TypeParameterOf,
                    inner.name.as_ref(),
                    NoteId::ATypeParameter,
                    self.anchor(at(first)),
                );
                self.report(Code::F005, at(n), vec![Arg::Name(name.clone()), declared]);
            } else if !name.is_missing() {
                first.insert(name, n);
            }
        }
    }

    /// Each of `defaults` sees the `members` (parameters, or fields) written before its own,
    /// inside the scopes around them. A name found in none of those gets a second look among
    /// its own and later ones, which are upcoming here ([`Self::report_default_reading_later`]).
    pub(super) fn resolve_defaults(&mut self, members: &[LocalId], defaults: &[(LocalId, ExprId)]) {
        if defaults.is_empty() {
            return;
        }
        self.in_scope(|ctx| {
            for &member in members {
                ctx.declare_upcoming(member);
            }
            // Both lists are in written order.
            let mut defaults = defaults.iter().peekable();
            for &member in members {
                if let Some(&(_, default)) = defaults.next_if(|&&(owner, _)| owner == member) {
                    ctx.scopes.enter_default_of(member);
                    ctx.resolve_expr(default);
                }
                ctx.bring_into_scope(member);
            }
        });
    }

    /// Reports the default of `owner` naming `read`: `owner` itself (`F012`), or a parameter or
    /// field written after it (`F009`). Either way the use resolves to `read`, so its type is
    /// known and nothing else is reported.
    pub(super) fn report_default_reading_later(
        &mut self,
        owner: LocalId,
        read: LocalId,
        anchor: ResolveAnchor,
    ) {
        let name_of = |local: LocalId| Arg::Name(self.body.locals[local].name.clone());
        if read == owner {
            let args = vec![name_of(owner)];
            self.report(Code::F012, anchor, args);
            return;
        }
        // Language specification → Declarations → Scope, rules 6 and 7: a parameter's value can
        // be worked out in the body instead; a field's, in a function.
        let (written, instead) = if let (LocalOrigin::Field, Some(record)) =
            (self.body.locals[read].origin, self.item_name())
        {
            (
                Arg::Note(NoteId::FieldOf, Box::new([Arg::Name(record.clone())])),
                NoteId::AFunction,
            )
        } else {
            (Arg::Note(NoteId::AParameter, Box::new([])), NoteId::TheBody)
        };
        let args = vec![
            name_of(owner),
            name_of(read),
            written,
            Arg::Note(instead, Box::new([])),
        ];
        self.report(Code::F009, anchor, args);
    }
}
