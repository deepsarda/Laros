//! The names in a tag: an element that no browser has, one that markup can't hold, a component that isn't written in
//! Laros, and an event that no browser sends (Language specification → Markup → Tags, rules 1 and 8).

use laros_base::Name;
use laros_diagnostics::{Edit, messages::T029, nearest_name};

use crate::body::{AttrPrefix, AttrValue, Element, ElementId};
use crate::browser_names::{element_names, event_names, is_browser_event, is_element};
use crate::scope::FileBinding;
use crate::std_lib::LibraryFile;

use super::ctx::ResolveCtx;
use super::nearest::{Sort, Wanted, binding_sort};
use super::{Resolution, ResolveAnchor};

impl ResolveCtx<'_> {
    /// Checks the names in the tag of `id`, whose own name is resolved if it's a component's.
    pub(super) fn check_tag(&mut self, id: ElementId) {
        let element = &self.body.elements[id];
        let tag = element.tag.as_str();
        let takes_events = if element.is_component {
            self.check_origin(id);
            let of = self.out.element_resolutions.get(id);
            let item = match of {
                Some(Resolution::Std(id)) => LibraryFile::component(id.name()),
                _ => None,
            };
            item.is_some_and(|item| LibraryFile::takes_events(&item.key))
        } else {
            self.check_element_name(id);
            // The script of another one sends what it likes.
            !tag.contains('-')
        };
        if takes_events {
            self.check_events(id);
        }
    }

    /// Reports a component out of a package or a binding file: React's and Vue's don't run in Laros (Language
    /// specification → Modules → npm packages, rule 10).
    fn check_origin(&mut self, id: ElementId) {
        let Some(Resolution::External(binding)) = self.out.element_resolutions.get(id) else {
            return;
        };
        let from = match binding {
            FileBinding::PackageImport { package, .. } => package.clone(),
            FileBinding::BindingFileExport { file, .. } => file.as_str().to_owned(),
            FileBinding::ImportedNamespace { .. }
            | FileBinding::Asset { .. }
            | FileBinding::LocalItem(_)
            | FileBinding::ImportedItem(_)
            | FileBinding::ImportError => return,
        };
        let tag = self.body.elements[id].tag.clone();
        let at = ResolveAnchor::ElementName(id);
        self.report(T029::FromAPackage { tag, from }, at);
    }

    fn check_element_name(&mut self, id: ElementId) {
        let element = &self.body.elements[id];
        let at = ResolveAnchor::ElementName(id);
        // A component that's declared as `card`, or whose import finds none, has its error there.
        let declared = self.file_scope.bindings.get(&element.tag);
        let is_told = matches!(
            declared.map(binding_sort),
            Some(None | Some(Sort::Component))
        );
        match element.tag.as_str() {
            _ if is_told || element.tag.is_missing() => {}
            "script" => self.report(T029::Script {}, at),
            "style" => self.report(T029::Style {}, at),
            "link" if is_stylesheet(element) => self.report(T029::Stylesheet {}, at),
            "html" | "body" if !self.at.item.is_root_layout() => {
                let tag = element.tag.clone();
                self.report(T029::OnlyInTheRootLayout { tag }, at);
            }
            name if name.contains('-') || is_element(name) => {}
            name => {
                let tag = element.tag.clone();
                let component = self.nearest_name_of_kind(&tag, Wanted::Component);
                let component = component.filter(|it| it.as_str().eq_ignore_ascii_case(name));
                if let Some(component) = component {
                    let edit = self.renaming(at, component.as_str());
                    self.report_with(
                        T029::ComponentInLowercase { tag, component },
                        at,
                        Some(edit),
                    );
                } else if let Some(near) = nearest_name(name, element_names()).map(Name::new) {
                    let edit = self.renaming(at, near.as_str());
                    self.report_with(T029::NearElement { tag, near }, at, Some(edit));
                } else {
                    self.report(T029::NoSuchElement { tag }, at);
                }
            }
        }
    }

    /// Reports each event with nearly the name of one that browsers send, and `done`, which an action and a form
    /// have. Any other may come from a script.
    fn check_events(&mut self, id: ElementId) {
        for (attr, on) in self.body.elements[id].attrs.iter().enumerate() {
            let event = on.name.as_str();
            // Some browsers have events of their own, like `webkitfullscreenchange`.
            let is_known = is_browser_event(event) || event.starts_with("webkit");
            if on.prefix != AttrPrefix::On || on.name.is_missing() || is_known {
                continue;
            }
            let attr = attr as u32;
            let at = ResolveAnchor::AttrName { element: id, attr };
            if event == "done" {
                self.report(T029::DoneIsNoEvent {}, at);
            } else if let Some(near) = nearest_name(event, event_names()).map(Name::new) {
                let edit = Edit::unsafe_replace(self.anchor(at), format!("on:{near}"));
                let event = on.name.clone();
                self.report_with(T029::NoSuchEvent { event, near }, at, Some(edit));
            }
        }
    }
}

/// Whether `element`, a `<link>`, loads a stylesheet.
fn is_stylesheet(element: &Element) -> bool {
    let is_one = |word: &str| word.eq_ignore_ascii_case("stylesheet");
    element.attrs.iter().any(|attr| {
        attr.prefix == AttrPrefix::Plain
            && attr.name.as_str() == "rel"
            && matches!(&attr.value, AttrValue::Text(rel) if rel.split_ascii_whitespace().any(is_one))
    })
}
