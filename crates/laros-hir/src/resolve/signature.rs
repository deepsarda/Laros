//! Signatures: the types one writes, and its defaults (Front end → Scopes inside a body, last
//! paragraphs; Declarations → Scope, rules 6 and 7). A declaration's stand in its signature
//! body; a nested function's, in the body around it, and go through the same code here.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::{
    Anchor, Arg, BodyPart, BodyRef, Message, NoteId,
    messages::{F005, F009, F012, F061, G008},
};

use crate::body::{Body, ClauseTypes, ExprId, LocalId, LocalOrigin, TypeRef, TypeRefId};
use crate::file_kind::FileKind;
use crate::item_tree::{ItemKey, ItemKind};
use crate::misplaced::takes;
use crate::scope::{FileScope, ProjectNames};
use crate::std_lib::{StdId, StdKind};

use super::ctx::ResolveCtx;
use super::elsewhere::takes_an_impl;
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
    let (entries, types) = (&body.signature_entries, &body.signature_types);
    let mut ctx = ResolveCtx::new(at, body, file_scope, file_kind, project);
    ctx.with_own_type_params(|ctx| {
        ctx.in_scope(|ctx| {
            ctx.resolve_signature_types(item.kind);
            ctx.under_clauses(&types.clauses, |ctx| {
                ctx.seeing_parameters(&body.params, |ctx| {
                    ctx.resolve_attributes(&entries.attr_args);
                    for entry in &entries.param_attr_args {
                        ctx.resolve_attribute(&entry.attr, &entry.args);
                    }
                });
                ctx.resolve_defaults((&body.params, &types.params), &entries.param_defaults);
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
            ctx.resolve_defaults((&body.fields, &types.fields), &entries.field_defaults);
        });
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
                let message = F005 {
                    name,
                    first: self.local_declared(first),
                };
                self.report(message, ResolveAnchor::Local(local));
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
            .chain(&types.declared);
        for &ty in after_fields {
            self.resolve_type_ref(ty);
        }
        // In the file of the tokens, it's an error that it's there at all (`F057`).
        if kind == ItemKind::Impl
            && takes(self.file_kind, kind)
            && let Some(ty) = types.declared
        {
            self.check_impl_is_beside(ty);
        }
        for &ty in &types.env {
            let errors_before = self.out.diagnostics.len();
            self.resolve_type_ref(ty);
            self.check_text_form(ty, errors_before);
        }
    }

    /// Reports the type `ty` of an `impl` when it isn't declared in this file (Types → Where an impl block goes,
    /// rule 1). For one that's found nowhere, [`MissingName`](super::MissingName) looks in the other files.
    fn check_impl_is_beside(&mut self, ty: TypeRefId) {
        let TypeRef::Named { path, .. } = &self.body.types[ty] else {
            return;
        };
        let parts: Vec<&str> = path.segments.iter().map(Name::as_str).collect();
        let name = Arg::from(parts.join("."));
        let message: Message = match self.out.type_resolutions.get(ty) {
            Some(Resolution::Item(item))
                if item.file != self.at.item.file && takes_an_impl(item.kind) =>
            {
                let file = Arg::At(Anchor::File(item.file.clone()));
                let ways = NoteId::Lines.with([NoteId::MoveTheImplTo.with([file])]);
                F061::InAnotherFile { name, ways }.into()
            }
            Some(Resolution::Std(std)) if std.kind() == StdKind::Type => {
                F061::BuiltIn { name }.into()
            }
            // `dom.Event`
            Some(Resolution::Std(StdId::DOM) | Resolution::External(_)) => {
                F061::NotInLaros { name }.into()
            }
            _ => return,
        };
        self.report(message, ResolveAnchor::TypeRef(ty));
    }

    /// Reports the built-in type `ty` of a variable of `env` when it has no text form (API reference →
    /// 5.2 The text-form rule): one that holds others, like `List<string>` or `Money<Inr>`, `Bytes`,
    /// `Json` or `Password`. That's the one error for the type, whose own errors start at
    /// `errors_before`: the `int` in `List<int>` goes with it. Whether a type of the project has a text
    /// form waits for type checking.
    fn check_text_form(&mut self, ty: TypeRefId, errors_before: usize) {
        let ty = if let TypeRef::Nullable(of) = self.body.types[ty] {
            of
        } else {
            ty
        };
        if let TypeRef::Named { args, .. } = &self.body.types[ty]
            && let Some(Resolution::Std(std)) = self.out.type_resolutions.get(ty)
            && (!args.is_empty() || matches!(std.name(), "Bytes" | "Json" | "Password"))
        {
            let name = Arg::Text(std.name().into());
            self.out.diagnostics.truncate(errors_before);
            self.report(G008 { r#type: name }, ResolveAnchor::TypeRef(ty));
        }
    }

    /// The types clauses write, and the names their `where`s constrain. `own` is the type
    /// parameters of the function the clauses are on; on a declaration that can't have a
    /// `where`, it's `None`, and the names constrain nothing.
    pub(super) fn resolve_clauses(&mut self, clauses: &[ClauseTypes], own: Option<&[Name]>) {
        for clause in clauses {
            match clause {
                ClauseTypes::Requires(types) | ClauseTypes::Reports(types) => {
                    self.resolve_type_refs(types);
                }
                ClauseTypes::Uses(types) => {
                    self.in_uses_clause = true;
                    self.resolve_type_refs(types);
                    self.in_uses_clause = false;
                }
                ClauseTypes::Where(constraints) => {
                    for constraint in constraints {
                        if let Some(own) = own {
                            self.resolve_constrained(constraint.param, own);
                        }
                        self.resolve_type_ref(constraint.interface);
                    }
                }
            }
        }
    }

    fn resolve_type_refs(&mut self, types: &[TypeRefId]) {
        for &ty in types {
            self.resolve_type_ref(ty);
        }
    }

    /// Each of `defaults` sees the `members` (parameters, or fields, of these `types`) written before its own,
    /// inside the scopes around them. A name found in none of those gets a second look among
    /// its own and later ones, which are upcoming here ([`Self::report_default_reading_later`]).
    pub(super) fn resolve_defaults(
        &mut self,
        (members, types): (&[LocalId], &[TypeRefId]),
        defaults: &[(LocalId, ExprId)],
    ) {
        if defaults.is_empty() {
            return;
        }
        self.in_scope(|ctx| {
            for &member in members {
                ctx.declare_upcoming(member);
            }
            // Both lists are in written order.
            let mut defaults = defaults.iter().peekable();
            for (nth, &member) in members.iter().enumerate() {
                if let Some(&(_, default)) = defaults.next_if(|&&(owner, _)| owner == member) {
                    ctx.scopes.enter_default_of(member);
                    ctx.first_value = types.get(nth).map(|&ty| (default, ty));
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
            let message = F012 {
                name: name_of(owner),
            };
            self.report(message, anchor);
            return;
        }
        // Language specification → Declarations → Scope, rules 6 and 7: a parameter's value can
        // be worked out in the body instead; a field's, in a function.
        let (written, instead) = if let (LocalOrigin::Field, Some(record)) =
            (&self.body.locals[read].origin, self.item_name())
        {
            (
                Arg::Note(NoteId::FieldOf, Box::new([Arg::Name(record.clone())])),
                NoteId::AFunction,
            )
        } else {
            (Arg::Note(NoteId::AParameter, Box::new([])), NoteId::TheBody)
        };
        let message = F009 {
            name: name_of(owner),
            later: name_of(read),
            what: written,
            r#where: instead,
        };
        self.report(message, anchor);
    }
}
