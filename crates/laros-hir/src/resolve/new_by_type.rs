//! C#'s short `new()`, which makes a value of the type that's declared for it: `User u = new()` (API
//! reference → 3.10 JavaScript globals and what replaces them). Laros writes the type and its fields,
//! `User { … }`, and has a value of its own for an empty list.
//!
//! The type is looked for only once `new` is found nowhere, so a function of the program's own that's
//! called so is any function.

use laros_diagnostics::{Arg, NoteId};
use laros_syntax::{TypeInLaros, foreign_type, starting_value_example};

use crate::body::{Body, Expr, ExprId, Stmt, TypeRef, TypeRefId};
use crate::item_tree::ItemKind;

use super::ctx::ResolveCtx;
use super::foreign_type::written;
use super::replaced_name::quoted;
use super::{Resolution, ResolveAnchor};

impl ResolveCtx<'_> {
    /// What to write for the call of `new` whose callee is at `callee`: a value of the type declared
    /// for it, or, where none is written beside it, how one looks.
    pub(super) fn instead_of_new(&self, callee: ResolveAnchor) -> Arg {
        let made = if let ResolveAnchor::Expr(callee) = callee {
            self.made_by_new(callee)
        } else {
            None
        };
        made.map_or_else(
            || Arg::Note(NoteId::UseTheTypeAndItsFields, Box::new([])),
            |code| quoted(&code),
        )
    }

    fn made_by_new(&self, callee: ExprId) -> Option<String> {
        let body = self.body;
        let is_its_call = |value: ExprId| {
            let called = &body.exprs[value];
            matches!(called, Expr::Call { callee: called, .. } if *called == callee)
        };
        if let Some((_, ty)) = self.first_value.filter(|&(value, _)| is_its_call(value)) {
            return self.value_of(body, ty);
        }
        // A constant's value is all of its body, and its type stands in its signature.
        let [only] = body.blocks[body.root].stmts.as_slice() else {
            return None;
        };
        let is_constant = self.at.item.kind == ItemKind::Constant
            && matches!(body.stmts[*only], Stmt::Expr(value) if is_its_call(value));
        let signature = self.project.filter(|_| is_constant)?.signature()?;
        self.value_of(&signature, signature.signature_types.declared?)
    }

    /// A value of the type `ty` of `body`, one of this declaration's two. `None` where its name alone
    /// doesn't tell how one is written.
    fn value_of(&self, body: &Body, mut ty: TypeRefId) -> Option<String> {
        while let TypeRef::Nullable(inner) | TypeRef::Valueless(inner) = &body.types[ty] {
            ty = *inner;
        }
        let TypeRef::Named { path, args } = &body.types[ty] else {
            return None;
        };
        let name = written(path);
        let found = self.find_type(path.segments.first()?);
        let of_another_language = foreign_type(&name, None);
        let kind = match &found {
            Some(Resolution::Item(item)) => Some(item.kind),
            // One that's found nowhere is the program's own too, and lacks its import.
            None if of_another_language.is_none() => Some(ItemKind::Record),
            None => None,
            Some(found) => matches!(found, Resolution::External(_)).then_some(ItemKind::Record),
        };
        match kind {
            Some(ItemKind::Record) => return Some(format!("{name} {{ … }}")),
            Some(ItemKind::Newtype) => return Some(format!("{name}(…)")),
            Some(_) => return None,
            None => {}
        }
        let in_laros = if let Some(TypeInLaros::Named { name, .. }) = of_another_language {
            name
        } else {
            &*name
        };
        let in_laros = if args.is_empty() {
            in_laros.to_owned()
        } else {
            format!("{in_laros}<…>")
        };
        starting_value_example(&in_laros, false).map(str::to_owned)
    }
}
