//! Type parameters: those in scope around the code, the names a `where` constrains, and a type
//! parameter that takes a name already declared (Language specification → Types → Generics;
//! Declarations → Scope, rule 3).

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::{
    Anchor, Arg, ItemPart, Message, NoteId,
    messages::{F005, F034},
    nearest_name,
};

use crate::body::{InnerBodyId, TypeRef, TypeRefId};
use crate::declared::{declared_in, taken_in_file};

use super::ctx::ResolveCtx;
use super::{Resolution, ResolveAnchor};

/// The type parameters of one generic declaration around the code.
#[derive(Debug, Clone, Copy)]
pub(super) struct TypeParams<'a> {
    names: &'a [Name],
    /// The function inside the body they're of; `None` for the ones of the declaration the body
    /// belongs to.
    function: Option<InnerBodyId>,
}

impl<'a> ResolveCtx<'a> {
    /// Runs `f` with the type parameters of the declaration the body belongs to in scope.
    pub(super) fn with_own_type_params<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let names = &self.body.type_params;
        self.with_type_params(names, None, f)
    }

    /// Runs `f` with the type parameters of `function`, a function inside the body, in scope on
    /// top of any around it, once their names are checked.
    pub(super) fn with_type_params_of<R>(
        &mut self,
        function: InnerBodyId,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.check_type_params(function);
        let names = &self.body.inner[function].type_params;
        self.with_type_params(names, Some(function), f)
    }

    fn with_type_params<R>(
        &mut self,
        names: &'a [Name],
        function: Option<InnerBodyId>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        if names.is_empty() {
            return f(self);
        }
        self.type_params.push(TypeParams { names, function });
        let result = f(self);
        self.type_params.pop();
        result
    }

    pub(super) fn is_type_param(&self, name: &Name) -> bool {
        self.type_params_in_scope().any(|param| param == name)
    }

    /// The type parameters in scope, innermost declaration's last, those that lost their names
    /// included.
    pub(super) fn type_params_in_scope(&self) -> impl Iterator<Item = &'a Name> {
        self.type_params.iter().flat_map(|params| params.names)
    }

    /// Reports `F005` at each type parameter of `function`, a function inside this body, whose
    /// name is already declared: by a type parameter around the function, in the file's scope, or
    /// earlier in its own list (Declarations → Scope, rule 3). The type parameters of the
    /// declaration the body belongs to are checked with the file's scope.
    fn check_type_params(&mut self, function: InnerBodyId) {
        let names = &self.body.inner[function].type_params;
        let mut first: BTreeMap<&Name, u32> = BTreeMap::new();
        for (n, name) in (0..).zip(names) {
            if name.is_missing() {
                continue;
            }
            let earlier = first.get(name).copied();
            let error = self.type_name_taken(name).or_else(|| {
                let first = self.type_param_declared(Some(function), earlier?);
                let name = name.clone();
                Some(F005::AnythingElse { name, first }.into())
            });
            if let Some(error) = error {
                self.report(error, ResolveAnchor::TypeParam { function, param: n });
            } else {
                first.insert(name, n);
            }
        }
    }

    /// The error where `name` is already declared around a type parameter list: by a type parameter in
    /// scope, or in the file's scope. No local has a type's name: theirs start with a
    /// lowercase letter (Lexical structure → Names, rules 4 and 5).
    fn type_name_taken(&self, name: &Name) -> Option<Message> {
        let outer = self.type_params.iter().rev().find_map(|params| {
            let (n, _) = (0..).zip(params.names).find(|(_, param)| *param == name)?;
            let first = self.type_param_declared(params.function, n);
            let name = name.clone();
            Some(F005::AnythingElse { name, first }.into())
        });
        outer.or_else(|| {
            let first = self.file_scope.declared(name)?;
            Some(taken_in_file(name, first, false))
        })
    }

    /// What the `n`th type parameter of `function` is, or of the declaration the body belongs to
    /// when it's `None`: "the type parameter of `first`".
    fn type_param_declared(&self, function: Option<InnerBodyId>, n: u32) -> Arg {
        let (owner, place) = match function {
            Some(function) => (
                self.body.inner[function].name.as_ref(),
                self.anchor(ResolveAnchor::TypeParam { function, param: n }),
            ),
            None => (
                self.item_name(),
                Anchor::Item {
                    item: self.at.item.clone(),
                    part: ItemPart::TypeParam(n),
                },
            ),
        };
        declared_in(
            NoteId::TheTypeParameterOf,
            owner,
            NoteId::TheTypeParameter,
            place,
        )
    }

    /// The name before `is` in a `where` clause is one of the function's `own` type parameters
    /// (Types → Generics, rule 2): not a type in scope, nor a type parameter of a function
    /// around it. While one of its own lost its name to an error, or the name is one refused around it
    /// ([`Self::refused_in_head`]), that error is the one.
    pub(super) fn resolve_constrained(&mut self, constrained: TypeRefId, own: &[Name]) {
        let TypeRef::Named { path, .. } = &self.body.types[constrained] else {
            return;
        };
        let Some(name) = path.segments.first() else {
            return;
        };
        let resolution = if own.contains(name) {
            Resolution::TypeParam(name.clone())
        } else {
            let mut others = own.iter().chain(self.refused_in_head.iter().copied());
            let has_its_error = others.any(|other| other.is_missing() || other == name);
            if !name.is_missing() && !has_its_error {
                let near = nearest_name(name.as_str(), own.iter().map(Name::as_str));
                let near = near.map(Name::new);
                let name = name.clone();
                let message: Message = match near.clone() {
                    Some(near) => F034::Near { name, near }.into(),
                    None => F034::BehindWhere { name }.into(),
                };
                self.report_name(message, ResolveAnchor::TypeRef(constrained), near.as_ref());
            }
            Resolution::Unknown
        };
        self.out.type_resolutions.insert(constrained, resolution);
    }
}
