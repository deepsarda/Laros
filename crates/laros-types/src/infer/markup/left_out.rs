//! What a component's tag passes without an attribute, and which props it leaves out (Language specification →
//! Declarations → Parameters, and Markup → Slots).

use laros_base::Name;
use laros_diagnostics::messages::{T010, T023};
use laros_diagnostics::{Arg, BodyNode, Message, NoteId, nearest_name};
use laros_hir::{AttrPrefix, AttrValue, Element, ElementId, MarkupChild, is_browser_event};

use crate::decl::ParamSig;
use crate::fits::{FitSite, fits, std_adt_named};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::near_names::{left_of, near_of};
use super::attribute::{At, is_plain};
use super::handler::written;

/// The component that a tag names, and its props.
#[derive(Debug)]
pub(super) struct Props<'a> {
    pub(super) component: &'a Name,
    pub(super) params: &'a [ParamSig],
    /// Whether it's the library's, so nobody can declare another prop for it.
    pub(super) is_built_in: bool,
    /// Whether it's a store, whose tag gives it starting values.
    pub(super) is_store: bool,
}

impl Props<'_> {
    /// The error for the prop `prop`, which isn't there. The tag writes it with `prefix`, and may mean `near`, which
    /// is as a tag writes it. It hasn't passed those that are `left`.
    fn error(&self, prop: Name, prefix: AttrPrefix, near: Option<Name>, left: &[Name]) -> Message {
        let component = self.component.clone();
        if !self.is_built_in {
            // React writes `onKeyDown`, and HTML `onkeydown`.
            let written = prop.as_str().to_ascii_lowercase();
            let event = if prefix == AttrPrefix::On && is_browser_event(&written) {
                written.as_str()
            } else {
                written.strip_prefix("on").unwrap_or_default()
            };
            if let Some(near) = near {
                return T023::NearProp {
                    component,
                    prop,
                    near,
                }
                .into();
            }
            if is_browser_event(event) {
                let event = Name::new(event);
                return T023::NotPassedOn { component, event }.into();
            }
        } else if self.params.is_empty() {
            return T023::BuiltInTakesOnlyEvents { component, prop }.into();
        }
        // What stands between the tags is no attribute.
        let is_left = |it: &&ParamSig| left.contains(&it.name) && it.name.as_str() != "children";
        let others = self.params.iter().filter(is_left);
        let mut left: Vec<Name> = others.map(on_the_tag).collect();
        if left.is_empty() {
            return T023::NoPropLeft { component, prop }.into();
        }
        let wrong = if prefix == AttrPrefix::On {
            written(&prop)
        } else {
            prop.clone()
        };
        let near = nearest_name(wrong.as_str(), left.iter().map(Name::as_str));
        if let Some(near) = near.map(Name::new) {
            // It stands first, and the others stay as they're declared.
            left.sort_by_key(|it| *it != near);
        }
        let left = Arg::names(NoteId::Names, left);
        T023::UnknownProp {
            component,
            prop,
            left,
        }
        .into()
    }

    /// The error for a tag that fills `prop` more than once.
    fn filled_twice(&self, prop: Name) -> Message {
        let component = self.component.clone();
        T023::FilledTwice { component, prop }.into()
    }

    /// The event of `left` that `event` or nearly that means, whether the component names its events as in React or
    /// not, and its name without the `on`: `onSave` and `save`, for `save` and for `svae`.
    fn event_without_on(&self, event: &Name, left: &[Name]) -> Option<(Name, Name)> {
        let events = self
            .params
            .iter()
            .filter(|it| is_event(it) && left.contains(&it.name));
        let (props, events): (Vec<&Name>, Vec<Name>) = events
            .map(|it| (&it.name, without_on(&it.name, char::is_uppercase)))
            .unzip();
        let meant = if events.contains(event) {
            event.clone()
        } else {
            near_of(event, &events)?
        };
        let at = events.iter().position(|it| *it == meant)?;
        Some((props[at].clone(), meant))
    }
}

/// `name` without an `on` in front, if the letter behind it `starts_a_word`: `save` for `onSave`. A declared `online`
/// has none, while a tag's `onclick` does.
fn without_on(name: &Name, starts_a_word: fn(char) -> bool) -> Name {
    let mut rest = name.as_str().strip_prefix("on").unwrap_or_default().chars();
    match rest.next().filter(|&first| starts_a_word(first)) {
        Some(first) => Name::new(&format!("{}{}", first.to_lowercase(), rest.as_str())),
        None => name.clone(),
    }
}

impl InferCtx<'_> {
    /// Gives `prop`, the attribute `at` of the tag `element`, the error that its component has no such prop. Gives the
    /// one that it means, if the tag hasn't `passed` that one: one that's nearly called that, `onSave` for `on:save`, or
    /// `click` for `onClick` and `onclick`.
    pub(super) fn emit_no_prop<'n>(
        &mut self,
        (element, at): (ElementId, usize),
        props: &Props<'n>,
        (prefix, prop): (AttrPrefix, &Name),
        passed: impl Iterator<Item = &'n Name>,
    ) -> Option<Name> {
        let left = left_of(props.params.iter().map(|it| &it.name), passed);
        let near = near_of(prop, &left);
        let node = BodyNode::AttrName {
            element: element.into_raw(),
            attr: at as u32,
        };
        if prefix == AttrPrefix::On
            && !props.is_built_in
            && let Some((declared, event)) = props.event_without_on(prop, &left)
            && (event == *prop || near.is_none())
        {
            let calls_it = T023::EventIsCalled {
                component: props.component.clone(),
                event,
                prop: declared.clone(),
            };
            self.emit_name(node, calls_it.into(), None);
            return Some(declared);
        }
        let bare = without_on(prop, char::is_alphabetic);
        let near = match props.event_without_on(&bare, &left) {
            Some((declared, event)) if event == bare || near.is_none() => Some(declared),
            _ => near,
        };
        let mut declared = props.params.iter();
        let meant = declared.find(|it| near.as_ref() == Some(&it.name));
        let meant = meant.map(on_the_tag);
        let message = props.error(prop.clone(), prefix, meant.clone(), &left);
        // One of the library's lists what's left, and the first one there may still be wrong.
        let written_instead = meant.filter(|_| !props.is_built_in);
        self.emit_name(node, message, written_instead.as_ref());
        near
    }

    /// Whether the attribute `at` on the tag of a `component` is a `class:done` or a `style:color`, which has its
    /// error then: only an element has classes and styles (Language specification → Markup → Bindings).
    pub(super) fn refuse_binding(&mut self, at: &At<'_>, component: &Name) -> bool {
        let kind = match at.attr.prefix {
            AttrPrefix::Class => "class",
            AttrPrefix::Style => "style",
            AttrPrefix::Plain | AttrPrefix::On => return false,
        };
        let (component, name) = (component.clone(), at.attr.name.as_str());
        let binding = Name::new(&format!("{kind}:{name}"));
        self.emit_at(at, T023::OnlyOnAnElement { component, binding });
        self.read_attribute(at.attr);
        true
    }

    /// Checks what's between the tags of `elem` against the `props` of its component, and that each one it has to
    /// pass is there. Its attributes have `passed` those.
    pub(super) fn check_the_other_props(
        &mut self,
        elem_id: ElementId,
        elem: &Element,
        props: &Props<'_>,
        mut passed: Vec<Name>,
    ) {
        let params = props.params;
        let mut has_children = false;
        for child in &elem.children {
            match child {
                MarkupChild::Element(slot) if self.body.elements[*slot].tag.as_str() == "slot" => {
                    passed.push(self.check_slot(*slot, props, &passed));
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
                } else if let Some(prop) = self.open_slot(props, &passed) {
                    passed.push(prop.clone());
                    T023::ContentWithoutSlot { component, prop }.into()
                } else {
                    T023::TakesNoContent { component }.into()
                };
                self.emit_element(elem_id, mistake);
            } else if passed.contains(&children) {
                self.emit_element(elem_id, props.filled_twice(children.clone()));
            }
            passed.push(children);
        }

        // A `<slot>` that names no prop may be for any.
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

    /// Checks that `<slot name>` fills a prop of the component that takes markup, and that the tag hasn't `passed` it
    /// already. Gives its name, or the one that a misspelled name means. The missing name where the slot has none.
    fn check_slot(&mut self, slot: ElementId, props: &Props<'_>, passed: &[Name]) -> Name {
        let params = props.params;
        let attr = self.body.elements[slot].attrs.first();
        let bare = attr.filter(|it| matches!(it.value, AttrValue::Bare));
        let Some(name) = bare.map(|it| it.name.clone()) else {
            let prop = if let Some(attr) = attr.filter(|it| is_plain(it, "name"))
                && let AttrValue::Text(written) = &attr.value
                && !written.is_empty()
            {
                Name::new(written)
            } else {
                let open = self.open_slot(props, passed);
                open.unwrap_or_else(|| Name::new("footer"))
            };
            self.emit_element(slot, T023::SlotWithoutAProp { prop });
            return Name::missing();
        };
        if params.iter().any(|it| it.is_lost) {
            return name;
        }
        let Some(param) = params.iter().find(|it| it.name == name) else {
            let named = (AttrPrefix::Plain, &name);
            let near = self.emit_no_prop((slot, 0), props, named, passed.iter());
            return near.unwrap_or(name);
        };
        if passed.contains(&name) {
            self.emit_element_attr(slot, 0, props.filled_twice(name.clone()));
        } else if !self.takes_markup(param) {
            let expected = self.unifier.resolve_deep(&param.ty);
            let [found, expected] =
                [&std_adt_named("Markup", []), &expected].map(|ty| Arg::Ty(self.print_ty(ty)));
            self.emit_element_attr(slot, 0, T010::Mismatch { found, expected });
        }
        name
    }

    /// The prop that a `<slot>` on a tag may still fill, which has `passed` those. One that it needs comes first.
    fn open_slot(&self, props: &Props<'_>, passed: &[Name]) -> Option<Name> {
        let is_open = |it: &&ParamSig| {
            let is_named = !it.name.is_missing() && it.name.as_str() != "children";
            is_named && !passed.contains(&it.name) && self.takes_markup(it)
        };
        let open = props.params.iter().filter(is_open);
        let first = open.min_by_key(|it| may_be_left_out(it));
        first.map(|it| it.name.clone())
    }

    /// Whether a `<slot>` can fill this prop.
    fn takes_markup(&self, param: &ParamSig) -> bool {
        let expected = self.unifier.resolve_deep(&param.ty);
        let markup = std_adt_named("Markup", []);
        fits(self.db, &markup, &expected, FitSite::Normal).is_ok()
    }
}

/// Whether a tag may leave out this prop: one with a default, a nullable one, and an event.
fn may_be_left_out(param: &ParamSig) -> bool {
    param.has_default || is_event(param) || matches!(param.ty, Ty::Nullable(_))
}

/// This prop as a tag writes it: `on:close` for an event, and `label` for any other.
fn on_the_tag(param: &ParamSig) -> Name {
    if is_event(param) {
        written(&param.name)
    } else {
        param.name.clone()
    }
}

/// Whether this prop is an event, a function that returns `void`: `on:close` on a tag.
pub(super) fn is_event(param: &ParamSig) -> bool {
    matches!(&param.ty, Ty::Fn(function) if function.ret == Ty::Void)
}
