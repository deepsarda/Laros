//! `on:`: the function that an event runs (API reference → 12.5 Events).

use laros_base::Name;
use laros_diagnostics::messages::{T023, T026};
use laros_diagnostics::{Arg, BodyNode, Diagnostic, Edit};
use laros_hir::{AttrPrefix, AttrValue, Element, ElementId, Expr, ExprId, Stmt};

use crate::decl::ParamSig;
use crate::fits::{Border, FitSite, across};
use crate::packages::{is_of_a_package, type_of_browser};
use crate::ty::{Prim, Ty};

use super::super::InferCtx;
use super::super::member::Member;
use super::super::narrow::{Narrowed, Place};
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
        // A handler that takes nothing needs none of the browser's types, so they aren't read for it.
        let event = takes_event.then(|| self.event_named(at.tag, &at.attr.name));
        let mut expected = Ty::func(event.into_iter().collect::<Vec<_>>(), Ty::Void);
        // What `e.currentTarget` is, no type of an event says.
        let target = self.current_target(value);
        if let Some(place) = target.clone()
            && let Some(ty) = self.elements_of_tag(at.tag).into_iter().next()
        {
            self.narrow.apply(place, Narrowed { ty, case: None });
        }
        let ty = self.type_expr(value, Some(&expected));
        if let Some(place) = target {
            self.narrow.take(&place);
        }
        let resolved = self.unifier.resolve_deep(&ty);
        if let Ty::Fn(function) = &resolved {
            match &function.params[..] {
                [] => {}
                [param] if is_lambda || may_be_an_event(param) => {
                    // It may take more than this event, like any `dom.Event`.
                    let event = self.event_named(at.tag, &at.attr.name);
                    let takes_it = across(self.db, &event, param, Border::Anywhere).is_ok();
                    let given = if takes_it { param.clone() } else { event };
                    expected = Ty::func([given], Ty::Void);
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

    /// The types that the browser has for the element `tag`: `a` is one in HTML and one in SVG. The first is the usual one.
    /// `<Window>` and `<Document>` stand for the two objects with these names.
    pub(super) fn elements_of_tag(&self, tag: &str) -> Vec<Ty> {
        let of_browser = |name| type_of_browser(self.db, name, Vec::new());
        if matches!(tag, "Window" | "Document") {
            return of_browser(tag).into_iter().collect();
        }
        if tag.contains('-') {
            return of_browser("HTMLElement").into_iter().collect();
        }
        let lists = ["HTMLElementTagNameMap", "SVGElementTagNameMap"];
        let name = Name::new(tag);
        let elements = lists.map(|list| self.entry_of(&of_browser(list)?, &name));
        elements.into_iter().flatten().collect()
    }

    /// The type of the field `name` of the browser's type `list`.
    pub(in crate::infer) fn entry_of(&self, list: &Ty, name: &Name) -> Option<Ty> {
        let Ty::Adt(list) = list else {
            return None;
        };
        let member = self.declared_member(&list.def, &list.args, None, name, false)?;
        if let Member::Value { ty, .. } = member {
            Some(ty)
        } else {
            None
        }
    }

    /// The event that `on:name` gives on the element `tag`, as the browser's own lists of them say.
    fn event_named(&self, tag: &str, name: &Name) -> Ty {
        let elements = self.elements_of_tag(tag);
        let element = match elements.first() {
            Some(Ty::Adt(element)) => element.def.name(),
            _ => "HTMLElement",
        };
        let is_svg = element.starts_with("SVG");
        let of_all = if is_svg { "SVGElement" } else { "HTMLElement" };
        let mut lists = [element, of_all]
            .into_iter()
            .filter_map(|of| type_of_browser(self.db, &format!("{of}EventMap"), Vec::new()));
        let event = lists.find_map(|list| self.entry_of(&list, name));
        // An element of a project's own has events that nobody lists.
        let own = || type_of_browser(self.db, "Event", Vec::new()).filter(|_| tag.contains('-'));
        event.or_else(own).unwrap_or(Ty::Unknown)
    }

    /// The `e.currentTarget` in the lambda `handler`, which takes an event `e`.
    fn current_target(&self, handler: ExprId) -> Option<Place> {
        let Expr::Lambda(lambda) = self.body.exprs[handler] else {
            return None;
        };
        let &(event, _) = self.body.inner[lambda].params.first()?;
        let mut place = Place::local(event);
        place.fields.push(Name::new("currentTarget"));
        Some(place)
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
