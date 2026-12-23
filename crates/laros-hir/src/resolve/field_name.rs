//! A field's bare name, which "isn't a type name or a value in scope" (Language specification →
//! Expressions → Type names as values). There are three places for one: `field:` and
//! `itemField:` of a `FieldError`, and the first argument of `@field`.

use laros_base::Name;

use crate::body::{Body, Expr, ExprId, TypeRefId};
use crate::std_lib::StdId;

use super::Resolution;
use super::ctx::ResolveCtx;

impl ResolveCtx<'_> {
    /// Resolves `value`, which stands in one of the three places. A bare name there is a field's,
    /// even when a constant or a function has that name, so nothing is looked up: whether the
    /// record has the field waits for type checking ([`Resolution::FieldWaiting`]). Anything
    /// else, like `null`, is an expression as anywhere.
    pub(super) fn resolve_field_name(&mut self, value: ExprId) {
        if bare_value_name(self.body, value).is_some() {
            let waiting = Resolution::FieldWaiting;
            self.out.expr_resolutions.insert(value, waiting);
        } else {
            self.resolve_expr(value);
        }
    }

    /// Whether `field` of a record literal of the type `ty`, resolved already, is one of the
    /// three places. A record of the file's own called `FieldError` has none.
    pub(super) fn takes_field_name(&self, ty: TypeRefId, field: &Name) -> bool {
        matches!(field.as_str(), "field" | "itemField")
            && self.out.type_resolutions.get(ty) == Some(&Resolution::Std(StdId::FIELD_ERROR))
    }
}

/// The name `value` is, when it's one name and nothing more.
pub(super) fn bare_value_name(body: &Body, value: ExprId) -> Option<&Name> {
    let Expr::Path(path) = &body.exprs[value] else {
        return None;
    };
    match path.segments.as_slice() {
        [name] if !name.is_missing() => Some(name),
        _ => None,
    }
}
