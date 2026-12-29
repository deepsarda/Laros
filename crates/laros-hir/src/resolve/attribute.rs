//! An attribute's arguments. They're code, so a name in one is looked up like any other, apart
//! from the few arguments that name something no scope holds: a lint, a field, a destination.

use laros_base::Name;
use laros_syntax::values_of_check;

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
        self.with_enclosing(self.enclosing.runs_later(), |ctx| {
            for (position, arg) in args.iter().enumerate() {
                if let Some(text) = message_of_check(ctx.body, attr, args, arg) {
                    for hole in holes_of(ctx.body, arg.value) {
                        let at = ctx.anchor(ResolveAnchor::Expr(hole));
                        let error = text.wrong_value(ctx.body, hole, at, in_a_hole);
                        ctx.out.diagnostics.extend(error);
                    }
                } else if names_a_field(attr, position, arg) {
                    ctx.resolve_field_name(arg.value);
                } else if !names_no_value(ctx, attr, position, arg) {
                    ctx.caseless = caseless_name(ctx.body, attr, arg);
                    ctx.resolve_expr(arg.value);
                } else if matches!(attr.as_str(), "reads" | "writes") {
                    ctx.check_destination(arg.value);
                }
            }
        });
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

    /// Whether `name` is a destination of the config file. A tag of the file by that name, or an
    /// imported one, comes first.
    fn finds_destination(&self, name: &Name) -> bool {
        !self.file_scope.bindings.contains_key(name)
            && (self.project.destination_names()).is_some_and(|names| names.contains(name))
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

/// Whether the argument at `position` of `@attr` is a field's name: the first one of `@field`,
/// as in `@field(email, "…")` (Expressions → Type names as values).
fn names_a_field(attr: &Name, position: usize, arg: &CallArg) -> bool {
    attr.as_str() == "field" && position == 0 && arg.name.is_none()
}

/// The name that `arg` of `@attr` starts with where no union's case can stand, and what that place is:
/// a tag, like `Todos` in `@reads(Todos(owner: owner))` or in `@writes(Todos)`, or the function in
/// `@shared(paths: articlePaths())`.
fn caseless_name(body: &Body, attr: &Name, arg: &CallArg) -> Option<(ExprId, Place)> {
    let place = match (attr.as_str(), arg.name.as_ref().map(Name::as_str)) {
        ("reads" | "writes", None) => Place::Tag,
        ("shared", Some("paths")) => Place::List,
        _ => return None,
    };
    let name = if let Expr::Call { callee, .. } = &body.exprs[arg.value] {
        *callee
    } else {
        arg.value
    };
    matches!(body.exprs[name], Expr::Path(_)).then_some((name, place))
}

/// Whether the argument at `position` of `@attr` is a bare name of something no scope holds.
/// Such a name is left out of the resolutions, for the check that knows those names to read
/// (a destination's is [`ResolveCtx::check_destination`]):
///
/// - a lint's name, `@allow(unusedSelector, "…")` (Attributes → Silencing a lint, rule 1);
/// - the field of the function's result that holds the user's id, `@identity(user: userId)`,
///   which isn't one of the three places a field's name is read (API reference → 6.1 The session);
/// - a destination's name, `@writes(stripe)`: a tag the config file declares, whose spelling
///   the casing rules don't bind (Lexical structure → Names, rule 7). A capitalized name that
///   the config file doesn't declare is a tag of the project's own, in scope like any declaration.
fn names_no_value(ctx: &ResolveCtx<'_>, attr: &Name, position: usize, arg: &CallArg) -> bool {
    let Some(written) = bare_value_name(ctx.body, arg.value) else {
        return false;
    };
    match (attr.as_str(), arg.name.as_ref().map(Name::as_str)) {
        ("allow", None) => position == 0,
        ("identity", Some("user")) => true,
        ("reads" | "writes", None) => !written.is_capitalized() || ctx.finds_destination(written),
        _ => false,
    }
}
