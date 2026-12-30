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
use crate::fits::{FitSite, fits, has_text_form};
use crate::ty::{Prim, Ty};

use super::InferCtx;
use super::call::TypeParams;
use super::result::CatchBlockInfo;
use super::text::{mistake_in_text, text_of, type_of_text};

pub(super) use attribute::AddressOf;
use attribute::At;
use left_out::Props;

impl InferCtx<'_> {
    pub(super) fn check_element(&mut self, elem_id: ElementId) -> Ty {
        laros_base::maybe_grow(|| self.check_element_inner(elem_id))
    }

    fn check_element_inner(&mut self, elem_id: ElementId) -> Ty {
        let mut elem = self.body.elements[elem_id].clone();
        let is_boundary = elem.is_component && elem.tag.as_str() == "Boundary";

        let choice = if elem.is_component {
            None
        } else {
            self.check_attributes(elem_id, &elem)
        };

        // Component prop checks (unknown prop names, prop value types, missing required props).
        let key = self.component_of(elem_id).filter(|_| elem.is_component);
        let component = if let Some(comp_key) = &key {
            match &self.db.signature(comp_key).kind {
                ItemSignatureKind::Component(sig)
                | ItemSignatureKind::Page(sig)
                | ItemSignatureKind::Layout(sig) => Some(sig.clone()),
                ItemSignatureKind::Store => self.starting_values_of(comp_key),
                ItemSignatureKind::Function(_)
                | ItemSignatureKind::Record { .. }
                | ItemSignatureKind::Union { .. }
                | ItemSignatureKind::Newtype
                | ItemSignatureKind::Interface
                | ItemSignatureKind::Collection
                | ItemSignatureKind::Tag { .. }
                | ItemSignatureKind::Impl { .. }
                | ItemSignatureKind::Constant { .. }
                | ItemSignatureKind::Cookie { .. }
                | ItemSignatureKind::Metric { .. }
                | ItemSignatureKind::Session { .. }
                | ItemSignatureKind::Config { .. }
                | ItemSignatureKind::Tokens
                | ItemSignatureKind::Theme
                | ItemSignatureKind::Test
                | ItemSignatureKind::Setup
                | ItemSignatureKind::Missing => None,
            }
        } else {
            None
        };
        let is_store = key.as_ref().is_some_and(|key| key.kind == ItemKind::Store);
        if let Some(key) = &key
            && !is_store
            && !matches!(
                key.kind,
                ItemKind::Component | ItemKind::Page | ItemKind::Layout
            )
        {
            let (name, kind) = (elem.tag.clone(), item_kind_label(key.kind));
            self.emit_element(elem_id, T029::NotAComponent { name, kind });
        }
        let takes_events = key.as_ref().is_some_and(LibraryFile::takes_events);
        let is_built_in = (key.as_ref()).is_some_and(|key| key.file.in_library().is_some());

        if let Some(sig) = component.as_ref().filter(|_| !is_store) {
            self.check_events_have_on(elem_id, &mut elem, &sig.params);
        }

        // A generic component's tag is a call with its attributes as named arguments.
        let mut read = BTreeMap::new();
        let mut found_without_code = BTreeMap::new();
        let component_params = component.map(|sig: CallableSig| {
            let targs = self.fresh_type_args(&sig.type_params);
            let mut params = sig.params;
            for param in &mut params {
                param.ty = param.ty.subst_params(&targs);
            }
            let type_of =
                |name: &Name| params.iter().find(|it| it.is_called(name)).map(|it| &it.ty);
            let values = elem.attrs.iter().filter_map(|attr| {
                let AttrValue::Value(value) = attr.value else {
                    return None;
                };
                Some((value, type_of(&attr.name)?.clone()))
            });
            let values: Vec<(ExprId, Ty)> = values.collect();
            let mut without_code = Vec::new();
            for (index, attr) in elem.attrs.iter().enumerate() {
                if attr.prefix == AttrPrefix::Plain
                    && let Some(param) = type_of(&attr.name)
                    && let Some(found) = self.type_without_code(&attr.value, param)
                {
                    without_code.push((param.clone(), found.clone()));
                    found_without_code.insert(index, found);
                }
            }
            let of = TypeParams {
                of: elem.tag.as_str(),
                params: &sig.type_params,
                tys: &targs,
                without_code: Some(&without_code),
            };
            for mistake in self.solve_type_params(&of, &values, &mut read) {
                self.emit_element(elem_id, mistake);
            }
            if !targs.is_empty() {
                self.types.tag_type_args.insert(elem_id, targs);
            }
            params
        });

        let props = component_params.as_ref().map(|params| Props {
            component: &elem.tag,
            params,
            is_built_in,
        });
        let mut passed = Vec::new();
        let attrs = elem.attrs.iter().enumerate();
        for (attr_idx, attr) in attrs.filter(|_| elem.is_component) {
            let at = At {
                element: elem_id,
                index: attr_idx,
                attr,
                tag: elem.tag.as_str(),
            };
            // It's no prop: a new value starts the component over.
            if attr.prefix == AttrPrefix::Plain && attr.name.as_str() == "key" {
                self.check_text(&at, &attr.name, has_text_form);
                continue;
            }
            if takes_events && attr.prefix == AttrPrefix::On {
                self.check_handler(&at);
                passed.push(attr.name.clone());
                continue;
            }
            if props.is_some() && self.refuse_binding(&at, &elem.tag) {
                continue;
            }
            let mut meant = attr.name.clone();
            if let Some(props) = &props
                && matches!(attr.prefix, AttrPrefix::Plain | AttrPrefix::On)
                && !attr.name.is_missing()
                && !(props.params.iter()).any(|p| p.is_lost || p.is_called(&attr.name))
            {
                if is_store {
                    let (store, name) = (elem.tag.clone(), attr.name.clone());
                    let no_state = T023::NotAStartingValue { store, name };
                    self.emit_element_attr(elem_id, attr_idx as u32, no_state);
                } else {
                    let named = (attr.prefix, &attr.name);
                    let written = elem.attrs.iter().map(|attr| &attr.name);
                    let near = self.emit_no_prop((elem_id, attr_idx), props, named, written);
                    meant = near.unwrap_or(meant);
                }
            }
            let param = component_params
                .iter()
                .flatten()
                .find(|it| it.is_called(&meant));
            let expected_prop_ty = param.map(|it| it.ty.clone());
            passed.push(meant);

            if expected_prop_ty.is_some() && attr.prefix == AttrPrefix::On {
                self.check_event_without_code(&at);
            }
            match &attr.value {
                AttrValue::Bare
                | AttrValue::Text(_)
                | AttrValue::TextWithHoles(_)
                | AttrValue::Missing => {
                    let found = found_without_code.remove(&attr_idx);
                    if let Some((expected, found)) = expected_prop_ty.as_ref().zip(found) {
                        self.check_prop_without_code(&at, &elem, expected, &found);
                    } else {
                        self.read_attribute(attr);
                    }
                }
                AttrValue::Value(expr_id) => {
                    if let Some(expected) = expected_prop_ty.as_ref() {
                        // A tag has no `< >`, so what nothing says a type for has its error itself.
                        let is_open = self.unifier.resolve_deep(expected).contains_var();
                        let is_lambda = matches!(self.body.exprs[*expr_id], Expr::Lambda(_));
                        if is_open && !is_lambda && !self.is_read_alone(*expr_id) {
                            let _ = self.type_expr(*expr_id, None);
                        } else if attr.prefix == AttrPrefix::On {
                            let ty = match read.get(expr_id) {
                                Some(ty) => ty.clone(),
                                None => self.type_expr(*expr_id, Some(expected)),
                            };
                            self.check_function(*expr_id, &attr.name, &ty, expected);
                        } else {
                            self.check_value(*expr_id, expected, &read);
                        }
                    } else {
                        self.read_attribute(attr);
                    }
                }
            }
        }

        if let Some(key) = key.as_ref().filter(|_| !is_built_in) {
            self.check_tag_keeps_no_password(elem_id, key);
        }
        if let Some(props) = props.filter(|_| !is_store) {
            self.check_the_other_props(elem_id, &elem, &props, passed);
        }

        let is_select = elem.tag.as_str() == "select";
        let around = is_select.then(|| std::mem::replace(&mut self.choice, choice));

        // Children: skip `<Boundary>` `@catch` blocks and record them for Phase 3.
        for child in elem.children {
            match child {
                MarkupChild::Element(child_el) => {
                    let _ = self.check_element(child_el);
                }
                MarkupChild::Text(_) => {}
                MarkupChild::Insertion(expr_id) => {
                    self.check_inserted(expr_id);
                }
                MarkupChild::Stmt(stmt_id) => {
                    if is_boundary
                        && let Stmt::Catch {
                            error_local,
                            retry_local,
                            block,
                        } = self.body.stmts[stmt_id]
                    {
                        self.catch_blocks.push(CatchBlockInfo {
                            boundary_element: elem_id,
                            catch_stmt: stmt_id,
                            error_local,
                            retry_local,
                            block,
                        });
                        continue;
                    }
                    let _ = self.check_stmt(stmt_id, BlockRole::Markup, None);
                }
            }
        }

        if let Some(around) = around {
            self.choice = around;
        }
        crate::fits::std_adt_named("Markup", [])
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
    fn check_prop_without_code(&mut self, at: &At<'_>, elem: &Element, expected: &Ty, found: &Ty) {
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
            let component = elem.tag.clone();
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
