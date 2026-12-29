//! `on:`: the function that an event runs (API reference → 12.5 Events).

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T026;
use laros_hir::{AttrValue, Expr, ExprId, Stmt};

use crate::fits::FitSite;
use crate::ty::{PkgTypeId, Prim, Ty};

use super::super::InferCtx;
use super::attribute::At;

impl InferCtx<'_> {
    /// Checks the handler of an event of the browser. It takes the event or nothing, and gives nothing.
    pub(super) fn check_handler(&mut self, at: &At<'_>) {
        let AttrValue::Value(value) = at.attr.value else {
            self.read_attribute(at.attr);
            return self.check_event_without_code(at);
        };
        let takes_event = if let Expr::Lambda(lambda) = self.body.exprs[value] {
            !self.body.inner[lambda].params.is_empty()
        } else {
            false
        };
        let handler = |event: Option<Ty>| Ty::func(Vec::from_iter(event), Ty::Void);
        let mut expected = handler(takes_event.then(event));
        let ty = self.type_expr(value, Some(&expected));
        // Which of the browser's events it is comes with the types of `dom`.
        if let Ty::Fn(function) = self.unifier.resolve_deep(&ty)
            && let [Ty::JsValue | Ty::Package(_)] = &function.params[..]
        {
            expected = handler(function.params.first().cloned());
        }
        self.check_function(value, &at.attr.name, &ty, &expected);
    }

    /// Checks the function `value`, of type `ty`, that the event `name` of an element or a component runs. It's
    /// called as `expected` says.
    pub(super) fn check_function(&mut self, value: ExprId, name: &Name, ty: &Ty, expected: &Ty) {
        let ty = self.unifier.resolve_deep(ty);
        if matches!(ty.behind_null(), Ty::Fn(_)) || ty.contains_unknown() || ty == Ty::Never {
            self.check_fit_and_record(value, &ty, expected, FitSite::Normal);
        } else if !self.is_change(value) {
            let found = Arg::Ty(self.print_ty(&ty));
            let event = written(name);
            self.emit_expr(value, T026::NotAFunction { event, found });
        }
    }

    /// Gives the error of an event whose function is a text, `on:click="save()"`, or isn't there.
    pub(super) fn check_event_without_code(&mut self, at: &At<'_>) {
        let found = match &at.attr.value {
            AttrValue::Value(_) | AttrValue::Missing => return,
            AttrValue::Bare => Ty::Prim(Prim::Boolean),
            AttrValue::Text(_) | AttrValue::TextWithHoles(_) => Ty::Prim(Prim::String),
        };
        let found = Arg::Ty(self.print_ty(&found));
        let event = written(&at.attr.name);
        self.emit_element_attr(
            at.element,
            at.index as u32,
            T026::NotAFunction { event, found },
        );
    }

    /// Whether `value` is an assignment, which has its error for standing in `@{ }`.
    fn is_change(&self, value: ExprId) -> bool {
        let Expr::Block(block) = self.body.exprs[value] else {
            return false;
        };
        let last = self.body.blocks[block].stmts.last();
        last.is_some_and(|&last| matches!(self.body.stmts[last], Stmt::Assign { .. }))
    }
}

/// The event `name` as a tag writes it: `on:click`.
fn written(name: &Name) -> Name {
    Name::new(&format!("on:{name}"))
}

/// The type of every event of the browser.
fn event() -> Ty {
    Ty::Package(PkgTypeId {
        package: "dom".into(),
        name: "Event".into(),
    })
}
