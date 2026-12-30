//! What the error at a name that's found nowhere says: `F007`, and `F034` for a type. What helps goes by
//! what stands there: a new variable, a function that's called, a tag, a type of another file (Language
//! specification → Declarations → Scope).

use laros_base::Name;
use laros_diagnostics::{
    BodyPart, Change, Diagnostic, Edit, Message, Place as Side,
    messages::{F007, F034, T010},
};

use crate::body::{Body, TypeRef, TypeRefId};
use crate::declared::right_name;
use crate::item_tree::ItemKind;
use crate::scope::FileBinding;
use crate::std_lib::CurrencyId;

use super::ResolveAnchor;
use super::ctx::ResolveCtx;
use super::lookup::{Namespace, Next, Place};
use super::nearest::Wanted;

/// The tags of HTML that people write with a capital letter, as a component of theirs: `<Button>`.
const HTML_TAGS: [&str; 36] = [
    "a", "article", "aside", "button", "div", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6",
    "header", "img", "input", "label", "li", "main", "nav", "ol", "option", "p", "pre", "section",
    "select", "span", "table", "tbody", "td", "textarea", "th", "thead", "tr", "ul", "video",
];

impl ResolveCtx<'_> {
    /// Reports `name` at `at`, looked up in `namespace` and written as `wanted`, which nothing
    /// declares and which the table of words has no row for.
    pub(super) fn report_missing(
        &mut self,
        name: &Name,
        (namespace, wanted): (Namespace<'_>, Wanted),
        at: ResolveAnchor,
    ) {
        if matches!(namespace, Namespace::Value { .. }) && CurrencyId::of(name.as_str()).is_some() {
            let edit = self.renaming(at, &format!("Currency.{name}"));
            let name = name.clone();
            self.report_with(T010::CurrencyNotExpected { name }, at, Some(edit));
            return;
        }
        // The nearest name that may stand here, or with none near, the keyword that this one misspells. In a type, a
        // currency's own name lacks what's in front of it: `Price<Usd>`.
        let currency = CurrencyId::of(name.as_str()).filter(|_| wanted == Wanted::Type);
        let near = currency
            .map(|it| Name::new(&format!("Currency.{}", it.name())))
            .or_else(|| self.nearest_name_of_kind(name, wanted))
            .or_else(|| self.nearest_keyword(name, at));
        let is_type = matches!(wanted, Wanted::Type | Wanted::Used);
        if let Some(near) = near {
            let name = name.clone();
            let edit = self.renaming(at, near.as_str());
            let message: Message = if is_type {
                F034::Near { name, near }.into()
            } else {
                F007::Near { name, near }.into()
            };
            self.report_with(message, at, Some(edit));
        } else if wanted == Wanted::TypeHead {
            // The first part of a dotted type is a module, never a type (Types → Writing types, rule 6:
            // `Stripe.Checkout.Session`, `dom.HTMLCanvasElement`).
            let edit = self.without_what_is_in_front(at);
            self.report_with(F034::NothingImported { name: name.clone() }, at, edit);
        } else if is_type {
            self.report_missing_type(name, at);
        } else {
            self.report_missing_value(name, namespace, at);
        }
    }

    /// Reports `name` at `at` where it's a field or a function of the `impl`'s type that lacks its `self.`, and
    /// returns whether it is. A default and an attribute know no `self`.
    pub(super) fn report_of_self(&mut self, name: &Name, at: ResolveAnchor) -> bool {
        if !self.in_impl() || self.at.part != BodyPart::Block {
            return false;
        }
        let kind = self.project.members_of_self().get(name).copied();
        let Some((kind, ty)) = kind.zip(self.impl_type()) else {
            return false;
        };
        let message = F007::OfSelf {
            name: name.clone(),
            kind,
            r#type: ty,
        };
        let edit = Edit::unsafe_replace(self.anchor(at), format!("self.{name}"));
        self.report_with(Message::from(message), at, Some(edit));
        true
    }

    fn report_missing_type(&mut self, name: &Name, at: ResolveAnchor) {
        let is_one_letter = matches!(name.as_str().as_bytes(), [b'A'..=b'Z']);
        let is_in_function = matches!(
            self.at.item.kind,
            ItemKind::Function | ItemKind::Impl | ItemKind::Interface
        );
        let message: Message = if let Some(right) = right_name(name, true) {
            let name = name.clone();
            F034::UnknownInLowercase { name, right }.into()
        } else if is_one_letter && is_in_function {
            // The function lacks its `<T>`: one mistake, however often the `T` stands there.
            self.scopes.refuse(std::slice::from_ref(name));
            F034::SingleLetter { name: name.clone() }.into()
        } else {
            F034::Unknown { name: name.clone() }.into()
        };
        self.report(message, at);
    }

    fn report_missing_value(&mut self, name: &Name, namespace: Namespace<'_>, at: ResolveAnchor) {
        let shown = name.clone();
        let (next, place) = match namespace {
            Namespace::Value { next, place } => (next, place),
            Namespace::Component => {
                let tag = name.as_str().to_ascii_lowercase();
                let edit = HTML_TAGS
                    .contains(&tag.as_str())
                    .then(|| self.renaming(at, &tag));
                self.report_with(F007::Component { name: shown }, at, edit);
                return;
            }
            Namespace::CasePattern { .. } | Namespace::Type | Namespace::IsTarget => {
                self.report(F007::Unknown { name: shown }, at);
                return;
            }
        };
        if let Some(assigned) = self.assigned_at(at, next) {
            self.report_new_variable(name, assigned, at);
        } else if place == Place::Tag && !name.is_capitalized() {
            self.report(F007::Destination { name: shown }, at);
        } else if place == Place::Tag {
            self.report(F007::Tag { name: shown }, at);
        } else if self.at.item.kind == ItemKind::Config
            && !name.is_capitalized()
            && !self.may_be_a_text(at, next, place)
        {
            // Where no package's value goes, the config's check says what does.
            self.report(F007::FromAPackage { name: shown }, at);
        } else if next == Next::Arguments {
            self.report(F007::Function { name: shown }, at);
        } else if name.is_capitalized() {
            // No variable has such a name: it's a type's.
            self.report(F034::Unknown { name: shown }, at);
        } else if self.may_be_a_text(at, next, place) {
            let edit = Edit::unsafe_replace(self.anchor(at), format!("\"{name}\""));
            self.report_with(F007::UnknownOrAText { name: shown }, at, Some(edit));
        } else {
            self.report(F007::Unknown { name: shown }, at);
        }
    }

    /// Whether the name at `at` may be a text without its quotes: it's a whole value by itself, and where a
    /// variable's type stands in front, that's `string`.
    fn may_be_a_text(&self, at: ResolveAnchor, next: Next<'_>, place: Place) -> bool {
        let ResolveAnchor::Expr(name) = at else {
            return false;
        };
        let has_other_type = self
            .first_value
            .is_some_and(|(value, ty)| value == name && !is_string(self.body, ty));
        next == Next::Other
            && place == Place::Any
            && self.whole_value == Some(name)
            && !has_other_type
    }

    /// The edit that writes `right` in place of the name at `at`: in a closing tag too, where the name is
    /// an element's.
    pub(super) fn renaming(&self, at: ResolveAnchor, right: &str) -> Edit {
        let closing = if let ResolveAnchor::ElementName(element) = at
            && self.body.elements[element].has_closing_tag
        {
            Some(ResolveAnchor::ElementEndName(element))
        } else {
            None
        };
        let changes = std::iter::once(at).chain(closing).map(|at| Change::Text {
            at: self.anchor(at),
            place: Side::Replace,
            text: right.to_owned(),
        });
        Edit {
            changes: changes.collect(),
            safe: false,
        }
    }

    /// The edit that writes the dotted type at `at` as its last name alone, when the file has a type
    /// called that: `Todo` for `foo.Todo`.
    fn without_what_is_in_front(&self, at: ResolveAnchor) -> Option<Edit> {
        let ResolveAnchor::TypeSegment { ty, .. } = at else {
            return None;
        };
        let TypeRef::Named { path, .. } = &self.body.types[ty] else {
            return None;
        };
        let [_, name] = &path.segments[..] else {
            return None;
        };
        let (FileBinding::LocalItem(item) | FileBinding::ImportedItem(item)) =
            self.file_scope.bindings.get(name)?
        else {
            return None;
        };
        let dotted = self.anchor(ResolveAnchor::TypePath { ty, last: 1 });
        item.kind
            .is_type()
            .then(|| Edit::unsafe_replace(dotted, name.as_str()))
    }

    /// Reports `message` at `at`, with a quick fix when there's one.
    pub(super) fn report_with(
        &mut self,
        message: impl Into<Message>,
        at: ResolveAnchor,
        edit: Option<Edit>,
    ) {
        let mut error = Diagnostic::new(message, self.anchor(at));
        error.edit = edit;
        self.out.diagnostics.push(error);
    }
}

/// Whether the type `ty` is `string` or `string?`.
fn is_string(body: &Body, ty: TypeRefId) -> bool {
    match &body.types[ty] {
        TypeRef::Named { path, .. } => {
            matches!(&path.segments[..], [name] if name.as_str() == "string")
        }
        TypeRef::Nullable(inner) => is_string(body, *inner),
        TypeRef::Function { .. } | TypeRef::Missing => false,
    }
}
