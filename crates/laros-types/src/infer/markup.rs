//! Basic markup expression typing, component prop checks, and `<Boundary>` `@catch` deferral
//! (the checks of HTML, SVG, attributes, events and config aren't here yet).

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::messages::T023;
use laros_hir::{AttrValue, ElementId, Expr, ExprId, MarkupChild, Resolution, Stmt};

use crate::decl::{CallableSig, DeclDb, ItemSignatureKind};
use crate::ty::Ty;

use super::InferCtx;
use super::call::TypeParams;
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
                | ItemSignatureKind::Store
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
                self.emit_element_attr(
                    elem_id,
                    attr_idx as u32,
                    T023::UnknownProp {
                        component: elem.tag.clone(),
                        prop: attr.name.clone(),
                    },
                );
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
}
