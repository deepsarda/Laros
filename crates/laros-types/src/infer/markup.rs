//! Basic markup expression typing, component prop checks, and `<Boundary>` `@catch` deferral
//! (the checks of HTML, SVG, attributes, events and config aren't here yet).

use std::collections::BTreeMap;

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::messages::{T010, T023};
use laros_diagnostics::{Arg, Message};
use laros_hir::{
    AttrValue, Element, ElementId, Expr, ExprId, MarkupChild, Resolution, Stmt, ValueKind,
};

use crate::decl::{CallableSig, DeclDb, ItemSignatureKind, ParamSig, TypeDeclKind};
use crate::fits::{FitSite, fits};
use crate::ty::{Prim, Ty};

use super::InferCtx;
use super::call::TypeParams;
use super::expr::type_of_text;
use super::result::CatchBlockInfo;

impl InferCtx<'_> {
    pub(super) fn check_element(&mut self, elem_id: ElementId) -> Ty {
        laros_base::maybe_grow(|| self.check_element_inner(elem_id))
    }

    fn check_element_inner(&mut self, elem_id: ElementId) -> Ty {
        let elem = self.body.elements[elem_id].clone();
        let is_boundary = elem.is_component && elem.tag.as_str() == "Boundary";

        // Component prop checks (unknown prop names, prop value types, missing required props).
        let component = if elem.is_component
            && let Some(Resolution::Item(comp_key)) = self.res.element_resolutions.get(elem_id)
        {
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
                | ItemSignatureKind::Config
                | ItemSignatureKind::Tokens
                | ItemSignatureKind::Theme
                | ItemSignatureKind::Test
                | ItemSignatureKind::Setup
                | ItemSignatureKind::Missing => None,
            }
        } else {
            None
        };
        let element = self.res.element_resolutions.get(elem_id);
        let is_store =
            matches!(element, Some(Resolution::Item(key)) if key.kind == ItemKind::Store);

        // A generic component's tag is a call with its attributes as named arguments.
        let mut read = BTreeMap::new();
        let component_params = component.map(|sig: CallableSig| {
            let targs = self.fresh_type_args(&sig.type_params);
            let mut params = sig.params;
            for param in &mut params {
                param.ty = param.ty.subst_params(&targs);
            }
            let type_of = |name: &Name| params.iter().find(|it| it.name == *name).map(|it| &it.ty);
            let values = elem.attrs.iter().filter_map(|attr| {
                let AttrValue::Value(value) = attr.value else {
                    return None;
                };
                Some((value, type_of(&attr.name)?.clone()))
            });
            let values: Vec<(ExprId, Ty)> = values.collect();
            let of = TypeParams {
                of: elem.tag.as_str(),
                params: &sig.type_params,
                tys: &targs,
            };
            for mistake in self.solve_type_params(&of, &values, &mut read) {
                self.emit_element(elem_id, mistake);
            }
            if !targs.is_empty() {
                self.tag_type_args.insert(elem_id, targs);
            }
            params
        });

        let mut seen_props = Vec::new();
        for (attr_idx, attr) in elem.attrs.iter().enumerate() {
            seen_props.push(attr.name.clone());
            let expected_prop_ty = component_params.as_ref().and_then(|params| {
                params
                    .iter()
                    .find(|p| p.name.as_str() == attr.name.as_str())
                    .map(|p| p.ty.clone())
            });

            if let Some(params) = &component_params
                && attr.prefix == laros_hir::AttrPrefix::Plain
                && !attr.name.is_missing()
                && !params.iter().any(|p| p.is_lost || p.name == attr.name)
            {
                let (owner, name) = (elem.tag.clone(), attr.name.clone());
                let message: Message = if is_store {
                    T023::NotAStartingValue { store: owner, name }.into()
                } else {
                    T023::UnknownProp {
                        component: owner,
                        prop: name,
                    }
                    .into()
                };
                self.emit_element_attr(elem_id, attr_idx as u32, message);
            }

            if let Some(expected) = &expected_prop_ty
                && attr.prefix == laros_hir::AttrPrefix::Plain
            {
                self.check_prop_without_code(elem_id, attr_idx as u32, &elem, expected);
            }
            match &attr.value {
                AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => {}
                AttrValue::TextWithHoles(parts) => {
                    let _ = self.type_text(parts, None);
                }
                AttrValue::Value(expr_id) => {
                    if let Some(expected) = expected_prop_ty.as_ref() {
                        // A tag has no `< >`, so what nothing says a type for has its error itself.
                        let is_open = self.unifier.resolve_deep(expected).contains_var();
                        let is_lambda = matches!(self.body.exprs[*expr_id], Expr::Lambda(_));
                        if is_open && !is_lambda && !self.is_read_alone(*expr_id) {
                            let _ = self.type_expr(*expr_id, None);
                        } else {
                            self.check_value(*expr_id, expected, &read);
                        }
                    } else {
                        let _ = self.type_expr(*expr_id, None);
                    }
                }
            }
        }

        // One lost to an error may have stood for several, so any prop may be there.
        let has_lost = elem.attrs.iter().any(|attr| attr.name.is_missing());
        if let Some(params) = component_params.filter(|_| !has_lost) {
            for p in &params {
                if !p.has_default
                    && !p.is_lost
                    && !p.name.is_missing()
                    && !seen_props.iter().any(|s| s.as_str() == p.name.as_str())
                {
                    self.emit_element(
                        elem_id,
                        T023::MissingProp {
                            component: elem.tag.clone(),
                            prop: p.name.clone(),
                        },
                    );
                }
            }
        }

        // Children: skip `<Boundary>` `@catch` blocks and record them for Phase 3.
        for child in elem.children {
            match child {
                MarkupChild::Element(child_el) => {
                    let _ = self.check_element(child_el);
                }
                MarkupChild::Text(_) => {}
                MarkupChild::Insertion(expr_id) => {
                    let _ = self.type_expr(expr_id, None);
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
                    let _ = self.check_stmt(stmt_id, None);
                }
            }
        }

        crate::fits::std_adt_named("Markup", [])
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
        })
    }

    /// Checks a prop of the type `expected` whose attribute has no `@{ }`: a text in quotes, or its name
    /// alone, which is `true` (Language specification → Markup → Attributes).
    fn check_prop_without_code(
        &mut self,
        elem_id: ElementId,
        attr_idx: u32,
        elem: &Element,
        expected: &Ty,
    ) {
        let attr = &elem.attrs[attr_idx as usize];
        let found = match &attr.value {
            AttrValue::Value(_) | AttrValue::Missing => return,
            AttrValue::Bare => Ty::Prim(Prim::Boolean),
            AttrValue::Text(_) => type_of_text(Some(expected), false),
            AttrValue::TextWithHoles(_) => type_of_text(Some(expected), true),
        };
        let expected = self.unifier.resolve_deep(expected);
        if expected.contains_var() || fits(self.db, &found, &expected, FitSite::Normal).is_ok() {
            return;
        }
        let expected = Arg::Ty(self.print_ty(&expected));
        if matches!(attr.value, AttrValue::Bare) {
            let found = Arg::Ty(self.print_ty(&found));
            self.emit_element_attr(elem_id, attr_idx, T010::Mismatch { found, expected });
        } else {
            let component = elem.tag.clone();
            let prop = attr.name.clone();
            let no_text = T023::PropIsNoText {
                component,
                prop,
                expected,
            };
            self.emit_element_attr(elem_id, attr_idx, no_text);
        }
    }
}
