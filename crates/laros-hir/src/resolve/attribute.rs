//! An attribute's arguments. They're code, so a name in one is looked up like any other, apart
//! from the few arguments that name something no scope holds: a lint, a field, a destination.

use laros_base::Name;
use laros_syntax::values_of_check;

use crate::attributes::{AttributeParam, Takes, params_of_attribute};
use crate::body::{AttrArgs, Body, CallArg, Expr, ExprId, LocalId};
use crate::filled_text::{FilledText, holes_of, in_a_hole};

use super::ResolveAnchor;
use super::ctx::ResolveCtx;
use super::field_name::bare_value_name;
use super::lookup::{Namespace, Next, Place};
use super::nearest::{Sort, Wanted, binding_sort};

impl ResolveCtx<'_> {
    /// Resolves the attribute arguments of a declaration with `params`, which `resolve` goes
    /// through: they see the scopes around the declaration plus its parameters, as
    /// `@reads(Todos(owner: owner))` names the parameter `owner` (The front end → Scopes inside
    /// a body). An attribute on a `tag`'s parameter sees every one of them, its own and later
    /// ones included: only a default is ordered (Scope, rules 6 and 7).
    pub(super) fn seeing_parameters(
        &mut self,
        params: &[LocalId],
        resolve: impl FnOnce(&mut Self),
    ) {
        self.in_scope(|ctx| {
            for &local in params {
                ctx.bring_into_scope(local);
            }
            resolve(ctx);
        });
    }

    /// The arguments of each attribute, in the scopes the code stands in now.
    pub(super) fn resolve_attributes(&mut self, attributes: &[AttrArgs]) {
        for entry in attributes {
            self.resolve_attribute(&entry.attr, &entry.args);
        }
    }

    /// The arguments of `@attr`, if it has any. They're read when the declaration is compiled,
    /// so no initializer around it runs them.
    pub(super) fn resolve_attribute(&mut self, attr: &Name, args: &Option<Vec<CallArg>>) {
        let args = args.as_deref().unwrap_or_default();
        // An attribute of the library's own files says how those are read, and names nothing.
        let params = if self.at.item.file.in_library().is_some() {
            vec![None; args.len()]
        } else {
            params_of_attribute(attr, args)
        };
        self.with_enclosing(self.enclosing.runs_later(), |ctx| {
            for (arg, param) in args.iter().zip(params) {
                if let Some(text) = message_of_check(ctx.body, attr, args, arg) {
                    for hole in holes_of(ctx.body, arg.value) {
                        let at = ctx.anchor(ResolveAnchor::Expr(hole));
                        let error = text.wrong_value(ctx.body, hole, at, in_a_hole);
                        ctx.out.diagnostics.extend(error);
                    }
                } else {
                    ctx.resolve_argument(arg.value, param);
                }
            }
        });
    }

    /// The argument `value` for `param`, or for none that the attribute has.
    fn resolve_argument(&mut self, value: ExprId, param: Option<&AttributeParam>) {
        let name = bare_value_name(self.body, value);
        let place = match param.map_or(Takes::Value, |it| it.takes) {
            Takes::Field => return self.resolve_field_name(value),
            // It's left out of the resolutions, for the check that knows those names.
            Takes::Name | Takes::Lint if name.is_some() => return,
            Takes::Type => {
                let is_case =
                    |name: &Name| param.is_some_and(|it| it.cases.contains(&name.as_str()));
                if let Some(name) = name.filter(|it| it.is_capitalized() && !is_case(it)) {
                    let at = ResolveAnchor::Expr(value);
                    let found = self.resolve_global(name, Namespace::Type, at);
                    self.out.expr_resolutions.insert(value, found);
                    return;
                }
                None
            }
            Takes::Tag if self.names_a_destination(value) => return self.check_destination(value),
            Takes::Tag => Some(Place::Tag),
            Takes::List => Some(Place::List),
            Takes::Name | Takes::Lint | Takes::Value => None,
        };
        self.caseless = place.and_then(|place| Some((start_of(self.body, value)?, place)));
        self.resolve_expr(value);
    }

    /// Checks the name `value`, a destination's: one that the config file declares, or `push`, which Laros
    /// has itself (API reference → 8. Data: the database, tags and freshness). A `tag orders`, or an import that
    /// finds none, has its error there.
    fn check_destination(&mut self, value: ExprId) {
        if let Some(name) = bare_value_name(self.body, value)
            && let Some(destinations) = self.project.destination_names()
            && !destinations.contains(name)
            && name.as_str() != "push"
            && !matches!(
                self.file_scope.bindings.get(name).map(binding_sort),
                Some(None | Some(Sort::Tag))
            )
        {
            let (next, place) = (Next::Other, Place::Tag);
            let written = (Namespace::Value { next, place }, Wanted::Tag);
            self.report_missing(name, written, ResolveAnchor::Expr(value));
        }
    }

    /// Whether `value`, where a tag goes, is the name of a destination, `@writes(stripe)`: a tag that the config file
    /// declares, whose spelling the casing rules don't bind (Lexical structure → Names, rule 7). A capitalized name
    /// that the config file doesn't declare is a tag of the project's own, in scope like any declaration. One of the
    /// file by a destination's name, or an imported one, comes first.
    fn names_a_destination(&self, value: ExprId) -> bool {
        bare_value_name(self.body, value).is_some_and(|name| {
            let is_declared = !self.file_scope.bindings.contains_key(name)
                && (self.project.destination_names()).is_some_and(|names| names.contains(name));
            !name.is_capitalized() || is_declared
        })
    }
}

/// The text that `arg` of `@attr` is, if it's a string that's the `message:` of a built-in check. It has the `min`
/// and the `max` that `args` give the check, and the size of a `@maxSize`, which has no name there.
fn message_of_check(
    body: &Body,
    attr: &Name,
    args: &[CallArg],
    arg: &CallArg,
) -> Option<FilledText> {
    let (name, values) = values_of_check(attr.as_str())?;
    let named = |arg: &CallArg, name: &str| arg.name.as_ref().is_some_and(|it| it.as_str() == name);
    let is_string = matches!(body.exprs[arg.value], Expr::Str { tag: None, .. });
    if !is_string || !named(arg, "message") {
        return None;
    }
    let is_given = |value: &&str| *value == "size" || args.iter().any(|arg| named(arg, value));
    let values = values.iter().copied().filter(is_given).collect();
    Some(FilledText { name, values })
}

/// The name that `value` starts with: a tag, like `Todos` in `@reads(Todos(owner: owner))` or in `@writes(Todos)`, or
/// the function in `@shared(paths: articlePaths())`.
fn start_of(body: &Body, value: ExprId) -> Option<ExprId> {
    let name = if let Expr::Call { callee, .. } = &body.exprs[value] {
        *callee
    } else {
        value
    };
    matches!(body.exprs[name], Expr::Path(_)).then_some(name)
}
