//! What a component's tag passes without an attribute, and which props it leaves out (Language specification →
//! Declarations → Parameters, and Markup → Slots).

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T023};
use laros_hir::{Element, ElementId, MarkupChild};

use crate::decl::ParamSig;
use crate::fits::{FitSite, fits, std_adt_named};
use crate::ty::Ty;

use super::super::InferCtx;

impl InferCtx<'_> {
    /// Checks what's between the tags of `elem` against the props `params` of its component, and that each prop
    /// it has to pass is there.
    pub(super) fn check_the_other_props(
        &mut self,
        elem_id: ElementId,
        elem: &Element,
        params: &[ParamSig],
    ) {
        let mut passed: Vec<Name> = elem.attrs.iter().map(|attr| attr.name.clone()).collect();
        let mut has_children = false;
        for child in &elem.children {
            match child {
                MarkupChild::Element(slot) if self.body.elements[*slot].tag.as_str() == "slot" => {
                    let name = self.body.elements[*slot]
                        .attrs
                        .first()
                        .map(|attr| &attr.name);
                    let name = name.cloned().unwrap_or_else(Name::missing);
                    self.check_slot(*slot, &elem.tag, &name, params);
                    passed.push(name);
                }
                MarkupChild::Text(text) if text.bytes().all(|byte| byte.is_ascii_whitespace()) => {}
                MarkupChild::Element(_)
                | MarkupChild::Text(_)
                | MarkupChild::Insertion(_)
                | MarkupChild::Stmt(_) => has_children = true,
            }
        }
        if has_children {
            let children = Name::new("children");
            if !params.iter().any(|it| it.is_lost || it.name == children) {
                let component = elem.tag.clone();
                self.emit_element(
                    elem_id,
                    T023::UnknownProp {
                        component,
                        prop: children.clone(),
                    },
                );
            }
            passed.push(children);
        }

        // One lost to an error may have stood for several, so any prop may be there.
        if passed.iter().any(Name::is_missing) {
            return;
        }
        for param in params {
            let must_be_there =
                !param.is_lost && !param.name.is_missing() && !may_be_left_out(param);
            if !must_be_there || passed.contains(&param.name) {
                continue;
            }
            let component = elem.tag.clone();
            if param.name.as_str() == "children" {
                self.emit_element(elem_id, T023::MissingChildren { component });
            } else {
                let prop = param.name.clone();
                self.emit_element(elem_id, T023::MissingProp { component, prop });
            }
        }
    }

    /// Checks that `<slot name>` fills a prop of the component that takes markup.
    fn check_slot(&mut self, slot: ElementId, component: &Name, name: &Name, params: &[ParamSig]) {
        if name.is_missing() || params.iter().any(|it| it.is_lost) {
            return;
        }
        let Some(param) = params.iter().find(|it| it.name == *name) else {
            let (component, prop) = (component.clone(), name.clone());
            self.emit_element_attr(slot, 0, T023::UnknownProp { component, prop });
            return;
        };
        let markup = std_adt_named("Markup", []);
        let expected = self.unifier.resolve_deep(&param.ty);
        if !fits(self.db, &markup, &expected, FitSite::Normal).is_ok() {
            let [found, expected] = [&markup, &expected].map(|ty| Arg::Ty(self.print_ty(ty)));
            self.emit_element_attr(slot, 0, T010::Mismatch { found, expected });
        }
    }
}

/// Whether a tag may leave out this prop: one with a default, a nullable one, and an event, which is a function
/// that returns `void`.
fn may_be_left_out(param: &ParamSig) -> bool {
    let is_event = matches!(&param.ty, Ty::Fn(function) if function.ret == Ty::Void);
    param.has_default || is_event || matches!(param.ty, Ty::Nullable(_))
}
