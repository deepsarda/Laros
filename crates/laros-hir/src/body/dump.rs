//! Deterministic textual dump of [`Body`] for exhaustive snapshot testing.

use std::fmt::Write as _;

use laros_base::Name;

use super::model::Body;

impl Body {
    /// Produces a complete, deterministic textual dump of the entire body (every arena,
    /// block, statement, expression, pattern, element, local, inner body, type_params,
    /// styles, and diagnostic) for exhaustive full-structure snapshot testing.
    #[must_use]
    pub fn dump(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "root: block {}", self.root.into_raw());
        if !self.type_params.is_empty() {
            let tps: Vec<&str> = self.type_params.iter().map(Name::as_str).collect();
            let _ = writeln!(out, "type_params: <{}>", tps.join(", "));
        }
        if !self.params.is_empty() {
            out.push_str("params:");
            for &(local, ty) in &self.params {
                let _ = write!(
                    out,
                    " l{}({}: t{})",
                    local.into_raw(),
                    self.locals[local].name,
                    ty.into_raw()
                );
            }
            out.push('\n');
        }
        if !self.locals.is_empty() {
            out.push_str("locals:\n");
            for (id, loc) in self.locals.iter() {
                let _ = writeln!(out, "  l{}: {} ({:?})", id.into_raw(), loc.name, loc.origin);
            }
        }
        if !self.blocks.is_empty() {
            out.push_str("blocks:\n");
            for (id, blk) in self.blocks.iter() {
                let stmts: Vec<String> = blk
                    .stmts
                    .iter()
                    .map(|s| format!("s{}", s.into_raw()))
                    .collect();
                let _ = writeln!(
                    out,
                    "  b{} ({:?}): [{}]",
                    id.into_raw(),
                    blk.role,
                    stmts.join(", ")
                );
            }
        }
        if !self.stmts.is_empty() {
            out.push_str("stmts:\n");
            for (id, stmt) in self.stmts.iter() {
                let _ = writeln!(out, "  s{}: {:?}", id.into_raw(), stmt);
            }
        }
        if !self.exprs.is_empty() {
            out.push_str("exprs:\n");
            for (id, expr) in self.exprs.iter() {
                let _ = writeln!(out, "  e{}: {:?}", id.into_raw(), expr);
            }
        }
        if !self.pats.is_empty() {
            out.push_str("pats:\n");
            for (id, pat) in self.pats.iter() {
                let _ = writeln!(out, "  p{}: {:?}", id.into_raw(), pat);
            }
        }
        if !self.elements.is_empty() {
            out.push_str("elements:\n");
            for (id, elem) in self.elements.iter() {
                let _ = writeln!(out, "  el{}: {:?}", id.into_raw(), elem);
            }
        }
        if !self.types.is_empty() {
            out.push_str("types:\n");
            for (id, ty) in self.types.iter() {
                let _ = writeln!(out, "  t{}: {:?}", id.into_raw(), ty);
            }
        }
        if !self.inner.is_empty() {
            out.push_str("inner:\n");
            for (id, ib) in self.inner.iter() {
                let _ = writeln!(out, "  in{}: {:?}", id.into_raw(), ib);
            }
        }
        if !self.styles.is_empty() {
            out.push_str("styles:\n");
            for (id, st) in self.styles.iter() {
                let _ = writeln!(out, "  st{}: {:?}", id.into_raw(), st);
            }
        }
        if !self.signature_entries.attr_args.is_empty()
            || !self.signature_entries.param_defaults.is_empty()
            || !self.signature_entries.field_defaults.is_empty()
            || !self.signature_entries.field_attr_args.is_empty()
        {
            let _ = writeln!(out, "signature_entries: {:?}", self.signature_entries);
        }
        if !self.diagnostics.is_empty() {
            out.push_str("diagnostics:\n");
            for d in &self.diagnostics {
                let _ = writeln!(out, "  {}@e{}: {:?}", d.code, d.expr.into_raw(), d.args);
            }
        }
        out
    }
}
