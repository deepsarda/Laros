//! An attribute's arguments. They're code, so a name in one is looked up like any other, apart
//! from the few arguments that name something no scope holds: a lint, a field, a destination.

use laros_base::Name;

use crate::body::{AttrArgs, Body, CallArg, Expr, LocalId};

use super::ctx::ResolveCtx;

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

    /// The arguments of `@attr`. They're read when the declaration is compiled, so no
    /// initializer around it runs them.
    pub(super) fn resolve_attribute(&mut self, attr: &Name, args: &[CallArg]) {
        self.with_enclosing(self.enclosing.runs_later(), |ctx| {
            for (position, arg) in args.iter().enumerate() {
                if !names_no_value(ctx.body, attr, position, arg) {
                    ctx.resolve_expr(arg.value);
                }
            }
        });
    }
}

/// Whether the argument at `position` of `@attr` is a bare name of something no scope holds.
/// Such a name is left out of the resolutions, for the check that knows those names to read:
///
/// - a lint's name, `@allow(unusedSelector, "…")` (Attributes → Silencing a lint, rule 1);
/// - a field's name, `@field(email, "…")` and `@identity(user: userId)`, which "isn't a type
///   name or a value in scope" (Expressions → Type names as values);
/// - a destination's name, `@writes(stripe)`: a tag the config file declares, whose spelling
///   the casing rules don't bind (Lexical structure → Names, rule 7). A capitalized name there
///   is a tag of the project's own, which is in scope like any declaration.
fn names_no_value(body: &Body, attr: &Name, position: usize, arg: &CallArg) -> bool {
    let Expr::Path(path) = &body.exprs[arg.value] else {
        return false;
    };
    let [written] = path.segments.as_slice() else {
        return false;
    };
    match (attr.as_str(), arg.name.as_ref().map(Name::as_str)) {
        ("allow" | "field", None) => position == 0,
        ("identity", Some("user")) => true,
        ("reads" | "writes", None) => !written.is_capitalized(),
        _ => false,
    }
}
