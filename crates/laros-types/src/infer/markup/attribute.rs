//! The attributes of an HTML or SVG element: each value against what its attribute takes.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::messages::{T010, T026};
use laros_diagnostics::words::{self, Place};
use laros_diagnostics::{Anchor, Arg, BodyNode, Diagnostic, Message};
use laros_hir::{
    Attr, AttrPrefix, AttrValue, Element, ElementId, Expr, ExprId, Literal, LocalOrigin,
    Resolution, is_handler_attribute,
};

use crate::decl::DeclDb;
use crate::fits::{
    Border, FitSite, across, as_list_ty, fits, has_text_form, is_std_named, is_text_value,
    std_adt_named,
};
use crate::ty::{Prim, Ty};

use super::super::InferCtx;
use super::super::text::{mistake_in_text, text_of, type_of_text};
use super::control::Bound;
use super::kinds::{Address, Kind};

const BOOLEAN: Ty = Ty::Prim(Prim::Boolean);

/// The attribute whose address some code gives.
#[derive(Debug, Clone)]
pub(in crate::infer) struct AddressOf {
    attribute: Name,
    address: Address,
}

impl AddressOf {
    /// Whether it holds several addresses in one text.
    pub(in crate::infer) fn is_several(&self) -> bool {
        self.address == Address::Sources
    }
}

/// An attribute, and where it stands.
pub(super) struct At<'a> {
    pub(super) element: ElementId,
    pub(super) index: usize,
    pub(super) attr: &'a Attr,
    pub(super) tag: &'a str,
}

impl<'a> At<'a> {
    /// Each attribute of `elem`.
    pub(super) fn each(element: ElementId, elem: &'a Element) -> impl Iterator<Item = Self> {
        let tag = elem.tag.as_str();
        let attrs = elem.attrs.iter().enumerate();
        attrs.map(move |(index, attr)| Self {
            element,
            index,
            attr,
            tag,
        })
    }
}

impl InferCtx<'_> {
    /// Checks the attributes of `elem`, an HTML or SVG element. Gives what an `<option>` in it chooses, if
    /// it's a `<select>` with a `field`.
    pub(super) fn check_attributes(&mut self, element: ElementId, elem: &Element) -> Option<Ty> {
        let tag = elem.tag.as_str();
        // What `field` names says what a `value` beside it chooses, wherever the two stand.
        let field = At::each(element, elem).find(|at| is_plain(at.attr, "field"));
        let bound = field.map(|field| self.type_field(&field, elem));
        let choice = if tag == "option" {
            self.choice.clone()
        } else {
            // After an error there, nobody knows what's chosen.
            let of = |bound: &Option<Bound>| bound.as_ref().map_or(Ty::Unknown, Bound::choice);
            bound.as_ref().map(of)
        };
        for at in At::each(element, elem) {
            let attr = at.attr;
            let name = attr.name.as_str();
            match attr.prefix {
                AttrPrefix::Plain if name == "field" => {}
                AttrPrefix::Plain if name == "value" && is_choice(elem) => {
                    self.check_choice(&at, choice.as_ref());
                }
                AttrPrefix::Plain if name != "ref" => self.check_plain(&at, tag),
                AttrPrefix::Plain => self.check_ref(&at),
                AttrPrefix::On => self.check_handler(&at),
                AttrPrefix::Class => self.check_typed(&at, &BOOLEAN),
                AttrPrefix::Style => {
                    let name = Name::new(&format!("style:{name}"));
                    self.check_text(&at, &name, is_text_value);
                }
            }
        }
        if let Some(Some(bound)) = &bound {
            self.check_control(bound, elem);
        }
        // Without a `value`, it stands for its text.
        let has_value = |attr: &Attr| is_plain(attr, "value");
        if tag == "option"
            && let Some(choice) = &self.choice
            && !elem.attrs.iter().any(has_value)
            && let Some(mistake) = self.mistake_of_fit(&Ty::STRING, choice)
        {
            self.emit_element(element, mistake);
        }
        choice.filter(|_| tag == "select")
    }

    /// Reads what an attribute holds that has its error already, or that's on a component with one. What a value
    /// can't say by itself, like a `null`, is no error of its own then.
    pub(super) fn read_attribute(&mut self, attr: &Attr) {
        match &attr.value {
            AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => {}
            AttrValue::TextWithHoles(parts) => {
                let _ = self.type_text(parts, None);
            }
            AttrValue::Value(value) => {
                let _ = self.type_expr(*value, Some(&Ty::Unknown));
            }
        }
    }

    /// Checks a `ref=@{box}`: it names a `ref` of this body (Language specification → Declarations → ref, mount and
    /// effect).
    fn check_ref(&mut self, at: &At<'_>) {
        self.read_attribute(at.attr);
        let is_right = match at.attr.value {
            AttrValue::Value(value) => match self.res.expr_resolutions.get(value) {
                Some(Resolution::Local(local)) => {
                    self.body.locals[*local].origin == LocalOrigin::Ref
                }
                // An unknown name has its error.
                Some(Resolution::Unknown) => true,
                _ => false,
            },
            AttrValue::Bare
            | AttrValue::Text(_)
            | AttrValue::TextWithHoles(_)
            | AttrValue::Missing => false,
        };
        if !is_right {
            self.emit_at(at, T026::NotARef {});
        } else if let AttrValue::Value(value) = at.attr.value {
            self.check_type_of_ref(value, at.tag);
        }
    }

    /// Checks that the `ref` that `value` names has the type of its element, `tag`, or a wider one.
    fn check_type_of_ref(&mut self, value: ExprId, tag: &str) {
        let Some(Resolution::Local(local)) = self.res.expr_resolutions.get(value) else {
            return;
        };
        let Some(written) = self.types.local_ty.get(*local).cloned() else {
            return;
        };
        let elements = self.elements_of_tag(tag);
        let takes = |element| across(self.db, element, &written, Border::Anywhere).is_ok();
        if let Some(element) = elements.first()
            && !written.contains_unknown()
            && !elements.iter().any(takes)
        {
            let [found, expected] = [element, &written].map(|ty| Arg::Ty(self.print_ty(ty)));
            self.emit_expr(value, T010::Mismatch { found, expected });
        }
    }

    fn check_plain(&mut self, at: &At<'_>, tag: &str) {
        let name = &at.attr.name;
        // Each `on…` of HTML's has the row of `onclick`.
        let of_html = is_handler_attribute(name.as_str()).then_some("onclick");
        let mut words = [name.as_str()].into_iter().chain(of_html);
        if let Some(row) = words.find_map(|word| words::row(word, Place::Attribute)) {
            let anchor = self.anchor_of(at);
            self.diagnostics
                .push(Diagnostic::of_word(row, name.as_str(), anchor));
            self.read_attribute(at.attr);
            return;
        }
        if matches!(name.as_str(), "data-outdated" | "data-waiting") {
            let attribute = name.clone();
            self.emit_at(at, T026::SetByLaros { attribute });
            self.read_attribute(at.attr);
            return;
        }
        // Anywhere else the whole `<html>` has to go.
        let is_of_the_document = tag == "html" && self.item.is_root_layout();
        if is_of_the_document && matches!(name.as_str(), "lang" | "dir") {
            let attribute = name.clone();
            self.emit_at(at, T026::FromTheSettings { attribute });
            self.read_attribute(at.attr);
            return;
        }
        let is_in_quotes = matches!(
            at.attr.value,
            AttrValue::Text(_) | AttrValue::TextWithHoles(_)
        );
        match Kind::of(tag, name.as_str()) {
            // The script of a custom element says itself what a text in quotes means.
            Kind::OnOff if is_in_quotes && tag.contains('-') => {
                self.check_text(at, name, is_text_value);
            }
            Kind::OnOff if is_in_quotes => {
                let attribute = name.clone();
                self.emit_at(at, T026::OffInQuotes { attribute });
            }
            Kind::OnOff => self.check_typed(at, &Ty::nullable(BOOLEAN)),
            Kind::TrueOrFalse => {
                self.check_text(at, name, |db, ty| *ty == BOOLEAN || is_text_value(db, ty));
            }
            Kind::Address(address) => self.check_address(at, address),
            Kind::Html if matches!(at.attr.value, AttrValue::Text(_)) => {}
            Kind::Html => {
                self.check_typed(at, &Ty::nullable(std_adt_named("SafeHtml", [])));
            }
            Kind::Text => self.check_text(at, name, is_text_value),
        }
    }

    /// Checks an attribute that's written as a text, and named `name`. `takes` says which types it takes.
    pub(super) fn check_text(
        &mut self,
        at: &At<'_>,
        name: &Name,
        takes: impl Fn(&dyn DeclDb, &Ty) -> bool,
    ) {
        match &at.attr.value {
            AttrValue::Value(value) => {
                self.check_texts(*value, |this, ty| this.mistake_of_text(name, ty, &takes));
            }
            AttrValue::TextWithHoles(parts) => {
                let ty = self.type_text(parts, None);
                if let Some(mistake) = self.mistake_of_text(name, &ty, is_text_value) {
                    self.emit_at(at, mistake);
                }
            }
            AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => {}
        }
    }

    /// Checks the key of a loop's row: anything that has one text.
    pub(in crate::infer) fn check_key(&mut self, value: ExprId) {
        let key = Name::new("key");
        self.check_texts(value, |this, ty| {
            this.mistake_of_text(&key, ty, has_text_form)
        });
    }

    /// Checks `value`, which goes where any text is taken, also a number's or a date's. The values of a choice needn't
    /// have one type there, so each is asked for its `mistake` as if it stood there alone.
    pub(in crate::infer) fn check_texts(
        &mut self,
        value: ExprId,
        mistake: impl Fn(&Self, &Ty) -> Option<Message>,
    ) {
        let is_braces =
            |this: &Self, it| matches!(this.body.exprs[it], Expr::Map(_) | Expr::EmptyBraces);
        let is_null = matches!(self.body.exprs[value], Expr::Null);
        let says_nothing = is_null || is_braces(self, value) || self.is_read_alone(value);
        let around = std::mem::replace(&mut self.scope.gives_texts, true);
        let _ = self.type_expr(value, says_nothing.then_some(&Ty::Unknown));
        self.scope.gives_texts = around;
        for value in self.body.values_of(value) {
            let ty = self.types.expr_ty.get(value).unwrap_or(&Ty::Unknown);
            let ty = self.unifier.resolve_deep(ty);
            // Braces are no text, whatever stands in them.
            let is_map = is_braces(self, value) && ty != Ty::Void;
            let ty = if is_map { std_adt_named("Map", []) } else { ty };
            if let Some(mistake) = mistake(self, &ty) {
                self.emit_expr(value, mistake);
            }
        }
    }

    fn mistake_of_text(
        &self,
        name: &Name,
        ty: &Ty,
        takes: impl Fn(&dyn DeclDb, &Ty) -> bool,
    ) -> Option<Message> {
        let mut value = ty.behind_null();
        if let Ty::Owned(inner) = value {
            value = inner;
        }
        if value.contains_unknown() || *value == Ty::Never || takes(self.db, value) {
            return None;
        }
        let attribute = name.clone();
        let found = Arg::Ty(self.print_ty(value));
        let is_named = |name| is_std_named(value, name);
        let is_several = as_list_ty(value).is_some() || is_named("Set") || is_named("Map");
        Some(if is_private(value) {
            T026::Private { attribute, found }.into()
        } else if name.as_str() == "class" && (*value == BOOLEAN || is_several) {
            T026::Class { found }.into()
        } else if *value == BOOLEAN {
            T026::BooleanAsText { attribute }.into()
        } else {
            T026::NotAText { attribute, found }.into()
        })
    }

    fn check_address(&mut self, at: &At<'_>, address: Address) {
        let link = Ty::nullable(std_adt_named("Link", []));
        match &at.attr.value {
            AttrValue::Value(value) => {
                let of = AddressOf {
                    attribute: at.attr.name.clone(),
                    address,
                };
                let around = self.scope.address.replace(of);
                let _ = self.check_expr(*value, &link, FitSite::Normal);
                self.scope.address = around;
            }
            AttrValue::TextWithHoles(parts) => {
                let _ = self.type_text(parts, Some(&link));
                self.check_quoted(at, address, &link, &text_of(parts));
            }
            AttrValue::Text(text) => {
                self.check_quoted(at, address, &link, text);
            }
            AttrValue::Bare | AttrValue::Missing => {}
        }
    }

    fn check_quoted(&mut self, at: &At<'_>, address: Address, link: &Ty, text: &str) {
        if address != Address::Sources
            && let Some(mistake) = mistake_in_text(link, text)
        {
            self.emit_at(at, mistake);
        }
    }

    /// Whether the attribute here, where a `Link` is `expected`, takes a value of type `ty`.
    pub(in crate::infer) fn is_address(&self, ty: &Ty, expected: &Ty) -> bool {
        self.is_other_address(ty, expected) || fits(self.db, ty, expected, FitSite::Normal).is_ok()
    }

    /// Whether `actual` is one of the types that the attribute here takes where a `Link` is `expected`.
    pub(in crate::infer) fn is_other_address(&self, actual: &Ty, expected: &Ty) -> bool {
        let Some(of) = &self.scope.address else {
            return false;
        };
        let may_be_null = matches!(expected, Ty::Nullable(_)) || !matches!(actual, Ty::Nullable(_));
        let value = actual.behind_null();
        may_be_null
            && is_std_named(expected.behind_null(), "Link")
            && of
                .address
                .also()
                .iter()
                .any(|name| is_std_named(value, name))
    }

    /// The error for a value of type `actual` that's no address, if the attribute here has one of its own.
    pub(in crate::infer) fn mistake_of_address(&self, actual: &Ty) -> Option<Message> {
        let of = self.scope.address.as_ref()?;
        let value = actual.behind_null();
        let attribute = of.attribute.clone();
        let found = Arg::Ty(self.print_ty(value));
        let is_text = *value == Ty::STRING || is_std_named(value, "Url");
        match of.address {
            _ if is_private(value) => Some(T026::Private { attribute, found }.into()),
            Address::Source | Address::Sources => {
                Some(T026::NotASource { attribute, found }.into())
            }
            Address::Form if !is_text => Some(T026::FormAction { found }.into()),
            Address::Form | Address::Page | Address::Other => None,
        }
    }

    /// Checks the `value` of an `<option>`, a radio button or a checkbox: what the `field` beside or around it
    /// holds, or anything with a text form where there's none.
    fn check_choice(&mut self, at: &At<'_>, choice: Option<&Ty>) {
        // Where a `field` holds something that has no text, like a record, no `value` can stand for it.
        let can_be_chosen = |ty: &&Ty| ty.contains_unknown() || has_text_form(self.db, ty);
        let Some(choice) = choice.filter(can_be_chosen) else {
            return self.check_text(at, &at.attr.name, has_text_form);
        };
        match &at.attr.value {
            AttrValue::Value(value) => return self.check_value(*value, choice, &BTreeMap::new()),
            // It stands for `null`: none is chosen.
            AttrValue::Text(text) if text.is_empty() && matches!(choice, Ty::Nullable(_)) => return,
            AttrValue::Text(text) if text.is_empty() => {
                if self
                    .mistake_of_fit(&type_of_text(Some(choice), false), choice)
                    .is_some()
                {
                    let expected = Arg::Ty(self.print_ty(choice));
                    self.emit_at(at, T026::NothingChosen { expected });
                }
                return;
            }
            AttrValue::Text(_)
            | AttrValue::TextWithHoles(_)
            | AttrValue::Bare
            | AttrValue::Missing => {}
        }
        if let Some(found) = self.type_without_code(&at.attr.value, choice) {
            self.check_prop_without_code(at, choice, &found);
        }
    }

    /// Checks an attribute that takes one type, `expected`.
    fn check_typed(&mut self, at: &At<'_>, expected: &Ty) {
        let ty = match &at.attr.value {
            AttrValue::Value(value) => {
                return self.check_value(*value, expected, &BTreeMap::new());
            }
            AttrValue::Text(text) => {
                self.type_lit(&Literal::String(text.as_str().into()), Some(expected))
            }
            AttrValue::TextWithHoles(parts) => self.type_text(parts, Some(expected)),
            AttrValue::Bare | AttrValue::Missing => return,
        };
        if let Some(mistake) = self.mistake_of_fit(&ty, expected) {
            self.emit_at(at, mistake);
        }
    }

    /// The error for a text of type `ty`, which no expression says, where an `expected` belongs.
    fn mistake_of_fit(&self, ty: &Ty, expected: &Ty) -> Option<Message> {
        let expected = self.unifier.resolve_deep(expected);
        let is_known = !ty.contains_unknown() && !expected.contains_unknown();
        if !is_known || fits(self.db, ty, &expected, FitSite::Normal).is_ok() {
            return None;
        }
        let [found, expected] = [ty, &expected].map(|ty| Arg::Ty(self.print_ty(ty)));
        Some(T010::Mismatch { found, expected }.into())
    }

    fn anchor_of(&self, at: &At<'_>) -> Anchor {
        self.anchor_at(BodyNode::AttrName {
            element: at.element.into_raw(),
            attr: at.index as u32,
        })
    }

    pub(super) fn emit_at(&mut self, at: &At<'_>, message: impl Into<Message>) {
        self.emit_element_attr(at.element, at.index as u32, message);
    }
}

/// Whether it's the attribute `name`, without a prefix.
pub(super) fn is_plain(attr: &Attr, name: &str) -> bool {
    attr.prefix == AttrPrefix::Plain && attr.name.as_str() == name
}

/// The attribute `name` of `elem`, without a prefix.
pub(super) fn plain_attr<'a>(elem: &'a Element, name: &str) -> Option<&'a Attr> {
    elem.attrs.iter().find(|attr| is_plain(attr, name))
}

/// Whether the `value` of `elem` is one of several choices.
fn is_choice(elem: &Element) -> bool {
    let is_choosing = |attr: &Attr| {
        is_plain(attr, "type")
            && matches!(&attr.value, AttrValue::Text(text) if matches!(&**text, "radio" | "checkbox"))
    };
    match elem.tag.as_str() {
        "option" => true,
        "input" => elem.attrs.iter().any(is_choosing),
        _ => false,
    }
}

/// Whether a value of `ty` is somebody's own, so that it doesn't belong in a page as it is.
fn is_private(ty: &Ty) -> bool {
    matches!(ty, Ty::Pii(_)) || is_std_named(ty, "Password")
}
