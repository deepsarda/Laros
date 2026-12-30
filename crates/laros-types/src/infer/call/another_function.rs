//! A call of a function of the library where another one was meant, which has nearly the same name or belongs to the list
//! itself: `sortedWith` for `scores.sorted(compareScores)`, and `prices.max()` for `math.max(prices)`.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::messages::T015;
use laros_diagnostics::{BodyNode, Diagnostic, Edit};
use laros_hir::{
    CallArg, Expr, ExprId, LibraryFile, LibraryFunction, LibraryOwner, StdId, StdKind,
};

use crate::fits::as_list_ty;
use crate::ty::Ty;

use super::super::InferCtx;
use super::library::Form;

impl InferCtx<'_> {
    /// The function of the library that `callee`, called `name`, should be, since it takes the function passed first:
    /// `sortedWith` for `scores.sorted((number a, number b) => b - a)`. One that ends in `By` takes a function of one
    /// item, and one that ends in `With` takes one of two. Its type is in `read` then.
    pub(super) fn meant_for_a_function(
        &mut self,
        callee: ExprId,
        name: &Name,
        called: &[Form],
        args: &[CallArg],
        read: &mut BTreeMap<ExprId, Ty>,
    ) -> Option<(Name, Vec<LibraryFunction>)> {
        let passed = args.first().filter(|arg| arg.name.is_none())?.value;
        let owner = LibraryFile::at(&called.first()?.function.key.file)?.owner();
        let stem = name.as_str().strip_suffix("By").unwrap_or(name.as_str());
        let with = |ending| {
            let other = Name::new(&format!("{stem}{ending}"));
            let functions = LibraryFile::forms(owner, &other, true);
            (!functions.is_empty()).then_some((other, functions))
        };
        let by = with("By")?;
        let takes = if let Expr::Lambda(lambda) = self.body.exprs[passed] {
            self.body.inner[lambda].params.len()
        } else if matches!(self.body.exprs[passed], Expr::Path(_) | Expr::Field { .. }) {
            let ty = self.type_expr(passed, None);
            read.insert(passed, ty.clone());
            let Ty::Fn(function) = self.unifier.resolve_deep(&ty) else {
                return None;
            };
            function.params.len()
        } else {
            return None;
        };
        let (count, meant) = match takes {
            1 => ("one item", by),
            2 => ("two items", with("With")?),
            _ => return None,
        };
        if meant.0 == *name {
            return None;
        }
        let at = self.anchor_at(BodyNode::ExprName {
            expr: callee.into_raw(),
            name: 0,
        });
        let edit = Edit::unsafe_replace(at.clone(), meant.0.as_str());
        let (callee, other) = (name.clone(), meant.0.clone());
        let error = Diagnostic::new(
            T015::FunctionForAnother {
                callee,
                other,
                count,
            },
            at,
        );
        self.diagnostics.push(error.with_edit(edit));
        Some(meant)
    }

    /// Whether the call of a module's function gives it only a list, which has a function called `name` itself:
    /// `math.max(prices)`. The type of what it gives is in `read` then.
    pub(super) fn is_asked_of_the_list(
        &mut self,
        called: &[Form],
        name: &Name,
        args: &[CallArg],
        read: &mut BTreeMap<ExprId, Ty>,
    ) -> bool {
        let [list] = args else { return false };
        let owner = StdId::of("List", StdKind::Type).map(LibraryOwner::Std);
        let has_it = owner.is_some_and(|it| !LibraryFile::forms(it, name, true).is_empty());
        let is_enough = called.iter().any(|form| form.takes(args));
        if !has_it || is_enough || !self.is_read_alone(list.value) {
            return false;
        }
        let ty = self.type_expr(list.value, None);
        read.insert(list.value, ty.clone());
        as_list_ty(&self.unifier.resolve_deep(&ty)).is_some()
    }
}
