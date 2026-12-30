//! `on:`: the function that an event runs (API reference → 12.5 Events).

use laros_base::Name;
use laros_diagnostics::messages::{T023, T026};
use laros_diagnostics::{Arg, BodyNode, Diagnostic, Edit};
use laros_hir::{AttrPrefix, AttrValue, Element, ElementId, Expr, ExprId, Stmt};

use crate::decl::{DeclDb, ParamSig};
use crate::fits::FitSite;
use crate::packages::{DOM, is_of_a_package};
use crate::ty::{Prim, Ty};

use super::super::InferCtx;
use super::super::member::Member;
use super::attribute::At;
use super::left_out::is_event;

impl InferCtx<'_> {
    /// Gives each event among the `params` of a component that its tag writes as any other prop, `click=@{…}`, its
    /// error. From here on it's read as the `on:click=@{…}` that it means.
    pub(super) fn check_events_have_on(
        &mut self,
        id: ElementId,
        tag: &mut Element,
        params: &[ParamSig],
    ) {
        for (index, attr) in tag.attrs.iter_mut().enumerate() {
            let is_it = |param: &ParamSig| param.is_called(&attr.name) && is_event(param);
            // `key` is never a prop.
            if attr.prefix != AttrPrefix::Plain
                || attr.name.as_str() == "key"
                || !params.iter().any(is_it)
            {
                continue;
            }
            attr.prefix = AttrPrefix::On;
            let node = BodyNode::AttrName {
                element: id.into_raw(),
                attr: index as u32,
            };
            let (component, event) = (tag.tag.clone(), attr.name.clone());
            let (at, with_on) = (self.anchor_at(node), written(&event));
            let mut error = Diagnostic::new(T023::EventWithoutOn { component, event }, at.clone());
            error.edit = Some(Edit::safe_replace(at, with_on.as_str()));
            self.diagnostics.push(error);
        }
    }

    /// Checks the handler of an event of the browser. It takes the event or nothing, and gives nothing.
    pub(super) fn check_handler(&mut self, at: &At<'_>) {
        let AttrValue::Value(value) = at.attr.value else {
            self.read_attribute(at.attr);
            return self.check_event_without_code(at);
        };
        let written = &self.body.exprs[value];
        let is_lambda = matches!(written, Expr::Lambda(_));
        let takes_event =
            matches!(written, Expr::Lambda(id) if !self.body.inner[*id].params.is_empty());
        let event = [self.event_named(&at.attr.name)];
        let mut expected = Ty::func(event[..usize::from(takes_event)].to_vec(), Ty::Void);
        let ty = self.type_expr(value, Some(&expected));
        let resolved = self.unifier.resolve_deep(&ty);
        if let Ty::Fn(function) = &resolved {
            match &function.params[..] {
                [] => {}
                [param] if is_lambda || may_be_an_event(param) => {
                    expected = Ty::func(event, Ty::Void);
                }
                // A parameter without a type has an error of its own.
                _ if self.has_param_without_type(value) => {}
                params => {
                    let found = match params.len() {
                        1 => "1 value".to_owned(),
                        many => format!("{many} values"),
                    };
                    return self.emit_expr(value, T026::HandlerParameters { found });
                }
            }
        }
        self.check_function(value, &at.attr.name, &ty, &expected);
    }

    /// The event that `on:name` gives, as the browser's own list of them says.
    fn event_named(&self, name: &Name) -> Ty {
        let exports = self.db.package_exports(DOM);
        let events = exports.as_ref();
        let events = events.and_then(|them| them.get(DOM, "HTMLElementEventMap")?.ty.as_ref());
        if let Some(Ty::Adt(events)) = events
            && let Some(Member::Value { ty, .. }) =
                self.declared_member(&events.def, &events.args, None, name, false)
        {
            ty
        } else {
            Ty::Unknown
        }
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

/// Whether a function that takes a `param` may take an event: a type of a package, or one that nobody knows.
fn may_be_an_event(param: &Ty) -> bool {
    let param = param.behind_null();
    matches!(param, Ty::Unknown | Ty::JsValue | Ty::Var(_))
        || matches!(param, Ty::Adt(adt) if is_of_a_package(&adt.def))
}

/// The event `name` as a tag writes it: `on:click`.
pub(super) fn written(name: &Name) -> Name {
    Name::new(&format!("on:{name}"))
}
