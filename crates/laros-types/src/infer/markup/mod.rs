//! Markup: an element's attributes, the props of a component, what's between the tags, and the `@catch` of a
//! `<Boundary>`, which waits.

mod attribute;
mod control;
mod handler;
mod kinds;
mod labels;
mod left_out;

use std::collections::BTreeMap;

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T023, T029};
use laros_hir::{
    AssetKind, AttrPrefix, AttrValue, BlockRole, Element, ElementId, Expr, ExprId, FileBinding,
    LibraryFile, MarkupChild, Resolution, Stmt, ValueKind,
};

use crate::decl::{
    CallableSig, DeclDb, ItemSignatureKind, ParamSig, TypeDeclKind, item_kind_label,
};
use crate::fits::{FitSite, fits, has_text_form, std_adt_named};
use crate::ty::{Prim, Ty};

use super::InferCtx;
use super::call::TypeParams;
use super::result::CatchBlockInfo;
use super::text::{mistake_in_text, text_of, type_of_text, written_as_text};

pub(super) use attribute::AddressOf;
use attribute::{At, is_plain};
pub use kinds::{takes_an_address, takes_one_address};
use left_out::Props;

/// The attributes of a component's tag that were read for its type parameters.
#[derive(Default)]
struct Read {
    values: BTreeMap<ExprId, Ty>,
    /// Those without `@{ }`, like `first="a"` and `open`, by where they stand.
    without_code: BTreeMap<usize, Ty>,
}

impl InferCtx<'_> {
    pub(super) fn check_element(&mut self, elem_id: ElementId) -> Ty {
        laros_base::maybe_grow(|| self.check_element_inner(elem_id))
    }

    fn check_element_inner(&mut self, id: ElementId) -> Ty {
        let mut elem = self.body.elements[id].clone();
        let around = self.choice.clone();
        if elem.is_component {
            self.check_component(id, &mut elem);
        } else {
            let choice = self.check_attributes(id, &elem);
            if elem.tag.as_str() == "select" {
                self.choice = choice;
            }
        }
        // A component decides whether it shows what stands between its tags, and so it does for each `<slot>`.
        if elem.is_component || elem.tag.as_str() == "slot" {
            self.read_maybe(&[], |this| {
                this.check_children(id, &elem);
                Ty::Void
            });
        } else {
            self.check_children(id, &elem);
        }
        self.choice = around;
        std_adt_named("Markup", [])
    }

    /// Checks what the tag `elem` of a component passes, and that it leaves out nothing it has to pass.
    fn check_component(&mut self, id: ElementId, elem: &mut Element) {
        let key = self.component_of(id);
        let sig = (key.as_ref()).and_then(|key| self.signature_of_tag(id, &elem.tag, key));
        let Some((key, sig)) = key.zip(sig) else {
            for at in At::each(id, elem) {
                // It's no prop: a new value starts the component over.
                if is_plain(at.attr, "key") {
                    self.check_text(&at, &at.attr.name, has_text_form);
                } else {
                    self.read_attribute(at.attr);
                }
            }
            return;
        };
        let is_store = key.kind == ItemKind::Store;
        if !is_store {
            self.check_events_have_on(id, elem, &sig.params);
        }
        let (params, read) = self.solve_type_params_of_tag(id, elem, sig);
        let props = Props {
            component: &elem.tag,
            params: &params,
            is_built_in: key.file.in_library().is_some(),
            is_store,
        };
        let takes_events = LibraryFile::takes_events(&key);
        let mut passed = Vec::new();
        for at in At::each(id, elem) {
            if is_plain(at.attr, "key") {
                self.check_text(&at, &at.attr.name, has_text_form);
            } else if takes_events && at.attr.prefix == AttrPrefix::On {
                self.check_handler(&at);
                passed.push(at.attr.name.clone());
            } else if !self.refuse_binding(&at, &elem.tag) {
                passed.push(self.check_prop(&at, elem, &props, &read));
            }
        }
        if !props.is_built_in {
            self.check_tag_keeps_no_password(id, &key);
        }
        if !is_store {
            self.check_the_other_props(id, elem, &props, passed);
        }
    }

    /// What the attributes of a tag that names `key` are for: the parameters of a component, a page or a layout, or the
    /// starting values of a store. Anything else has its error then.
    fn signature_of_tag(
        &mut self,
        id: ElementId,
        tag: &Name,
        key: &ItemKey,
    ) -> Option<CallableSig> {
        if key.kind == ItemKind::Store {
            return self.starting_values_of(key);
        }
        if let ItemSignatureKind::Component(sig)
        | ItemSignatureKind::Page(sig)
        | ItemSignatureKind::Layout(sig) = &self.db.signature(key).kind
        {
            return Some(sig.clone());
        }
        let (name, kind) = (tag.clone(), item_kind_label(key.kind));
        self.emit_element(id, T029::NotAComponent { name, kind });
        None
    }

    /// Decides the type parameters of a generic component: its tag is a call with its attributes as named arguments.
    /// Gives its parameters with those types, and what was read for it.
    fn solve_type_params_of_tag(
        &mut self,
        id: ElementId,
        elem: &Element,
        sig: CallableSig,
    ) -> (Vec<ParamSig>, Read) {
        let targs = self.fresh_type_args(&sig.type_params);
        let mut params = sig.params;
        for param in &mut params {
            param.ty = param.ty.subst_params(&targs);
        }
        let mut read = Read::default();
        let (mut values, mut without_code) = (Vec::new(), Vec::new());
        for (index, attr) in elem.attrs.iter().enumerate() {
            let Some(param) = params.iter().find(|it| it.is_called(&attr.name)) else {
                continue;
            };
            if let AttrValue::Value(value) = attr.value {
                values.push((value, param.ty.clone()));
            } else if attr.prefix == AttrPrefix::Plain
                && let Some(found) = self.type_without_code(&attr.value, &param.ty)
            {
                without_code.push((param.ty.clone(), found.clone()));
                read.without_code.insert(index, found);
            }
        }
        let of = TypeParams {
            of: elem.tag.as_str(),
            params: &sig.type_params,
            tys: &targs,
            without_code: Some(&without_code),
        };
        for mistake in self.solve_type_params(&of, &values, &mut read.values) {
            self.emit_element(id, mistake);
        }
        if !targs.is_empty() {
            self.types.tag_type_args.insert(id, targs);
        }
        (params, read)
    }

    /// Checks the attribute `at` of `elem` against the prop that it passes. Gives that one's name: a misspelled one
    /// passes the prop that it means.
    fn check_prop(&mut self, at: &At<'_>, elem: &Element, props: &Props<'_>, read: &Read) -> Name {
        let attr = at.attr;
        let mut meant = attr.name.clone();
        if !props.params.iter().any(|it| it.is_lost || it.name == meant) {
            if props.is_store {
                let (store, name) = (elem.tag.clone(), meant.clone());
                self.emit_at(at, T023::NotAStartingValue { store, name });
            } else {
                let named = (attr.prefix, &attr.name);
                let written = elem.attrs.iter().map(|attr| &attr.name);
                let near = self.emit_no_prop((at.element, at.index), props, named, written);
                meant = near.unwrap_or(meant);
            }
        }
        let Some(param) = props.params.iter().find(|it| it.is_called(&meant)) else {
            self.read_attribute(attr);
            return meant;
        };
        let expected = &param.ty;
        if attr.prefix == AttrPrefix::On {
            self.check_event_without_code(at);
        }
        if let AttrValue::Value(value) = attr.value {
            // A tag has no `< >`, so what nothing says a type for has its error itself.
            let is_open = self.unifier.resolve_deep(expected).contains_var();
            let is_lambda = matches!(self.body.exprs[value], Expr::Lambda(_));
            if is_open && !is_lambda && !self.is_read_alone(value) {
                let _ = self.type_expr(value, None);
            } else if attr.prefix == AttrPrefix::On {
                let ty = match read.values.get(&value) {
                    Some(ty) => ty.clone(),
                    None => self.type_expr(value, Some(expected)),
                };
                self.check_function(value, &attr.name, &ty, expected);
            } else {
                self.check_value(value, expected, &read.values);
            }
        } else if let Some(found) = read.without_code.get(&at.index) {
            if written_as_text(found).is_some() {
                let place = (at.element, at.index as u32);
                self.types.quoted_props.insert(place, found.clone());
            }
            self.check_prop_without_code(at, expected, found);
        } else {
            self.read_attribute(attr);
        }
        meant
    }

    /// Checks what's between the tags of `elem`. The `@catch` of a `<Boundary>` isn't checked yet, only kept.
    fn check_children(&mut self, id: ElementId, elem: &Element) {
        let is_boundary = elem.is_component && elem.tag.as_str() == "Boundary";
        for child in &elem.children {
            match child {
                MarkupChild::Element(child) => {
                    let _ = self.check_element(*child);
                }
                MarkupChild::Text(_) => {}
                MarkupChild::Insertion(value) => self.check_inserted(*value),
                MarkupChild::Stmt(stmt) => {
                    if is_boundary
                        && let Stmt::Catch {
                            error_local,
                            retry_local,
                            block,
                        } = self.body.stmts[*stmt]
                    {
                        self.catch_blocks.push(CatchBlockInfo {
                            boundary_element: id,
                            catch_stmt: *stmt,
                            error_local,
                            retry_local,
                            block,
                        });
                    } else {
                        let _ = self.check_stmt(*stmt, BlockRole::Markup, None);
                    }
                }
            }
        }
    }

    /// The declaration that the tag `elem` of a component names. The built-in ones and what an imported SVG gives have
    /// theirs in the library.
    fn component_of(&self, elem: ElementId) -> Option<ItemKey> {
        let item = match self.res.element_resolutions.get(elem)? {
            Resolution::Item(key) => return Some(key.clone()),
            Resolution::Std(id) => LibraryFile::component(id.name()),
            Resolution::External(FileBinding::Asset {
                kind: AssetKind::Svg,
                ..
            }) => LibraryFile::component("Drawing"),
            Resolution::Local(_)
            | Resolution::TypeParam(_)
            | Resolution::SelfType
            | Resolution::External(_)
            | Resolution::Currency(_)
            | Resolution::CaseWaiting
            | Resolution::FieldWaiting
            | Resolution::Unknown => None,
        };
        Some(item?.key.clone())
    }

    /// What `<Theme mode="dark">` may give the store `key`: the first value of each plain `mut` (Language
    /// specification → Declarations → Stores, rule 1).
    fn starting_values_of(&self, key: &ItemKey) -> Option<CallableSig> {
        let decl = self.db.type_decl(key).filter(|decl| !decl.has_lost_part)?;
        let TypeDeclKind::Store { values, .. } = &decl.kind else {
            return None;
        };
        let state = values.iter().filter(|value| value.kind == ValueKind::Mut);
        let starting = state.map(|value| ParamSig {
            name: value.name.clone(),
            ty: value.ty.clone(),
            has_default: true,
            is_lost: false,
        });
        Some(CallableSig {
            type_params: Vec::new(),
            params: starting.collect(),
            requires: Vec::new(),
            uses: Vec::new(),
        })
    }

    /// Checks a prop of the type `expected` whose attribute is a text in quotes or its name alone, and so is a
    /// `found` (Language specification → Markup → Attributes).
    fn check_prop_without_code(&mut self, at: &At<'_>, expected: &Ty, found: &Ty) {
        let attr = at.attr;
        let expected = self.unifier.resolve_deep(expected);
        let mistake = match &attr.value {
            AttrValue::Text(text) => mistake_in_text(found, text),
            AttrValue::TextWithHoles(parts) => mistake_in_text(found, &text_of(parts)),
            AttrValue::Bare | AttrValue::Value(_) | AttrValue::Missing => None,
        };
        if let Some(mistake) = mistake {
            self.emit_at(at, mistake);
        }
        if expected.contains_var() || fits(self.db, found, &expected, FitSite::Normal).is_ok() {
            return;
        }
        if let Some(mistake) = self.mistake_of_label(found, &expected, FitSite::Normal) {
            self.emit_at(at, mistake);
            return;
        }
        let expected = Arg::Ty(self.print_ty(&expected));
        if matches!(attr.value, AttrValue::Bare) {
            let found = Arg::Ty(self.print_ty(found));
            self.emit_at(at, T010::Mismatch { found, expected });
        } else {
            let component = Name::new(at.tag);
            let prop = attr.name.clone();
            let no_text = T023::PropIsNoText {
                component,
                prop,
                expected,
            };
            self.emit_at(at, no_text);
        }
    }

    /// The type of an attribute that's a text in quotes, read where an `expected` is, or its name alone, which is
    /// `true`.
    fn type_without_code(&mut self, value: &AttrValue, expected: &Ty) -> Option<Ty> {
        match value {
            AttrValue::Value(_) | AttrValue::Missing => None,
            AttrValue::Bare => Some(Ty::Prim(Prim::Boolean)),
            AttrValue::Text(_) => Some(type_of_text(Some(expected), false)),
            AttrValue::TextWithHoles(parts) => Some(self.type_text(parts, Some(expected))),
        }
    }
}
