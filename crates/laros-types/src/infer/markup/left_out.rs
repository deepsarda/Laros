//! What a component's tag passes without an attribute, and which props it leaves out (Language specification →
//! Declarations → Parameters, and Markup → Slots).

use laros_base::Name;
use laros_diagnostics::messages::{T010, T023};
use laros_diagnostics::{Arg, Message, NoteId, nearest_name};
use laros_hir::{AttrPrefix, Element, ElementId, MarkupChild};

use crate::decl::ParamSig;
use crate::fits::{FitSite, fits, std_adt_named};
use crate::ty::Ty;

use super::super::InferCtx;
use super::handler::written;

/// The component that a tag names, and its props.
#[derive(Debug)]
pub(super) struct Props<'a> {
    pub(super) component: &'a Name,
    pub(super) params: &'a [ParamSig],
    /// Whether it's the library's, so nobody can declare another prop for it.
    pub(super) is_built_in: bool,
}

impl Props<'_> {
    /// The error for the prop `prop`, which isn't there. The tag writes it with `prefix`.
    pub(super) fn unknown(&self, prop: Name, prefix: AttrPrefix) -> Message {
        let component = self.component.clone();
        if !self.is_built_in {
            return T023::UnknownProp { component, prop }.into();
        }
        let on_the_tag = |name: &Name, is_event: bool| {
            if is_event {
                written(name)
            } else {
                name.clone()
            }
        };
        let others = self
            .params
            .iter()
            .filter(|it| it.name.as_str() != "children");
        let mut takes: Vec<Name> = others
            .map(|it| on_the_tag(&it.name, is_event(it)))
            .collect();
        if takes.is_empty() {
            return T023::BuiltInTakesOnlyEvents { component, prop }.into();
        }
        let wrong = on_the_tag(&prop, prefix == AttrPrefix::On);
        let near = nearest_name(wrong.as_str(), takes.iter().map(Name::as_str));
        if let Some(near) = near.map(Name::new) {
            // It stands first, and the others stay as they're declared.
            takes.sort_by_key(|it| *it != near);
        }
        let takes = Arg::names(NoteId::Names, takes);
        T023::BuiltInUnknownProp {
            component,
            prop,
            takes,
        }
        .into()
    }
}

impl InferCtx<'_> {
    /// Checks what's between the tags of `elem` against the `props` of its component, and that each one it has to
    /// pass is there.
    pub(super) fn check_the_other_props(
        &mut self,
        elem_id: ElementId,
        elem: &Element,
        props: &Props<'_>,
    ) {
        let params = props.params;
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
                    self.check_slot(*slot, &name, props);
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
                let mistake: Message = if props.is_built_in {
                    T023::BuiltInTakesNoContent { component }.into()
                } else {
                    let prop = children.clone();
                    T023::UnknownProp { component, prop }.into()
                };
                self.emit_element(elem_id, mistake);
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
            if param.name.as_str() == "children" && props.is_built_in {
                self.emit_element(elem_id, T023::BuiltInNeedsContent { component });
            } else if param.name.as_str() == "children" {
                self.emit_element(elem_id, T023::MissingChildren { component });
            } else {
                let prop = param.name.clone();
                self.emit_element(elem_id, T023::MissingProp { component, prop });
            }
        }
    }

    /// Checks that `<slot name>` fills a prop of the component that takes markup.
    fn check_slot(&mut self, slot: ElementId, name: &Name, props: &Props<'_>) {
        let params = props.params;
        if name.is_missing() || params.iter().any(|it| it.is_lost) {
            return;
        }
        let Some(param) = params.iter().find(|it| it.name == *name) else {
            let mistake = props.unknown(name.clone(), AttrPrefix::Plain);
            self.emit_element_attr(slot, 0, mistake);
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

/// Whether a tag may leave out this prop: one with a default, a nullable one, and an event.
fn may_be_left_out(param: &ParamSig) -> bool {
    param.has_default || is_event(param) || matches!(param.ty, Ty::Nullable(_))
}

/// Whether this prop is an event, a function that returns `void`: `on:close` on a tag.
fn is_event(param: &ParamSig) -> bool {
    matches!(&param.ty, Ty::Fn(function) if function.ret == Ty::Void)
}
