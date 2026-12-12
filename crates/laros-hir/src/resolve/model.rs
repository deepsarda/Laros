//! Position-free data structures for [`BodyResolution`] and [`BodyKinds`].

use std::collections::BTreeMap;
use std::fmt::Write as _;

use laros_base::Name;
use laros_diagnostics::{Arg, Code};

use crate::body::{ElementId, ExprId, InnerBodyId, LocalId, PatId, StmtId, TypeRefId};
use crate::item_tree::ItemKey;
use crate::scope::FileBinding;
use crate::std_lib::StdId;

/// What a single identifier or path head resolved to (`docs/design.md:28771-28780`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Resolution {
    /// A parameter, local variable, loop variable, pattern binding, or nested body function.
    Local(LocalId),
    /// A declaration of this file or an imported `.lr` item.
    Item(ItemKey),
    /// A declaration's generic type parameter (e.g. `T`).
    TypeParam(Name),
    /// The reserved `Self` type inside an `interface` or `impl`.
    SelfType,
    /// An imported binding file export, npm package export, namespace, or static asset.
    External(FileBinding),
    /// A standard library module, project module (`db`/`content`/`env`), type, function, or test helper.
    Std(StdId),
    /// A capitalized name that is no type in scope (union case waiting for type checking).
    CaseWaiting,
    /// Unresolved name (after emitting its single diagnostic, or from a failed import).
    Unknown,
}

/// Position-free anchor for a resolution diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolveAnchor {
    Expr(ExprId),
    Local(LocalId),
    TypeRef(TypeRefId),
    Pat(PatId),
    Element(ElementId),
    Stmt(StmtId),
}

/// Position-free diagnostic emitted during `body_resolution`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResolveDiagnostic {
    pub code: Code,
    pub anchor: ResolveAnchor,
    pub args: Vec<Arg>,
    /// Optional related local (e.g., the declaration below for `F006`, or existing decl for `F005`).
    pub related_local: Option<LocalId>,
}

/// Complete, position-free name resolution results for one [`crate::Body`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct BodyResolution {
    pub expr_resolutions: BTreeMap<ExprId, Resolution>,
    pub type_resolutions: BTreeMap<TypeRefId, Resolution>,
    pub pat_resolutions: BTreeMap<PatId, Resolution>,
    pub element_resolutions: BTreeMap<ElementId, Resolution>,
    /// Records locals whose name shadows a standard library module (e.g. `string format = "short"`),
    /// so type checking emits the exact diagnostic if `format.date(d)` is later attempted.
    pub shadowed_std_modules: BTreeMap<LocalId, Name>,
    pub diagnostics: Vec<ResolveDiagnostic>,
}

impl BodyResolution {
    /// Produces a complete, deterministic textual dump for exhaustive testing.
    #[must_use]
    pub fn dump(&self) -> String {
        let mut out = String::new();
        if !self.expr_resolutions.is_empty() {
            out.push_str("expr_resolutions:\n");
            for (id, res) in &self.expr_resolutions {
                let _ = writeln!(out, "  e{}: {:?}", id.into_raw(), res);
            }
        }
        if !self.type_resolutions.is_empty() {
            out.push_str("type_resolutions:\n");
            for (id, res) in &self.type_resolutions {
                let _ = writeln!(out, "  t{}: {:?}", id.into_raw(), res);
            }
        }
        if !self.pat_resolutions.is_empty() {
            out.push_str("pat_resolutions:\n");
            for (id, res) in &self.pat_resolutions {
                let _ = writeln!(out, "  p{}: {:?}", id.into_raw(), res);
            }
        }
        if !self.element_resolutions.is_empty() {
            out.push_str("element_resolutions:\n");
            for (id, res) in &self.element_resolutions {
                let _ = writeln!(out, "  el{}: {:?}", id.into_raw(), res);
            }
        }
        if !self.shadowed_std_modules.is_empty() {
            out.push_str("shadowed_std_modules:\n");
            for (loc, name) in &self.shadowed_std_modules {
                let _ = writeln!(out, "  l{}: {}", loc.into_raw(), name);
            }
        }
        if !self.diagnostics.is_empty() {
            out.push_str("diagnostics:\n");
            for d in &self.diagnostics {
                let _ = writeln!(
                    out,
                    "  {}@{:?} (related={:?}): {:?}",
                    d.code, d.anchor, d.related_local, d.args
                );
            }
        }
        out
    }
}

/// Execution kind of a body or inner body (`docs/design.md:28923`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyKind {
    /// Top-level server/client/worker functions, tasks (`action`/`formFor`), and constants/setup.
    WaitedCalls,
    /// Components, pages, layouts, stores, event handlers, body functions, effects, timers.
    Lifetime,
    /// Test blocks and test-file helpers.
    Test,
}

/// Computed [`BodyKind`] for a declaration's root body and every nested [`InnerBodyId`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BodyKinds {
    pub root: BodyKind,
    pub inner: BTreeMap<InnerBodyId, BodyKind>,
}
