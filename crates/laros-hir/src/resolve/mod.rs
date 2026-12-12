//! `body_resolution`, `resolve_signature_body`, and `body_kinds`
//! (`docs/design.md:9388-9442, 28709-28781, 28923`).
//!
//! Every structure here is 100% position-free (referencing only HIR arena IDs and
//! `ItemKey`s) so comment/whitespace edits backdate cleanly in Salsa.

mod expr;
mod model;
mod scope_rules;
mod stmt;

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;
use laros_diagnostics::{Arg, Code};

use crate::body::{Body, Expr, InnerBodyId, InnerBodyOrigin, LocalId, Stmt};
use crate::file_kind::FileKind;
use crate::item_tree::ItemKind;
use crate::scope::FileScope;
use crate::std_lib::{StdId, StdKind, is_std_module_name};

pub use model::{
    BodyKind, BodyKinds, BodyResolution, Resolution, ResolveAnchor, ResolveDiagnostic,
};

/// Resolves every name inside `body` against `file_scope` and the standard library
/// (`docs/design.md:9388-9442, 28709-28781`).
#[must_use]
pub fn resolve_body(
    item_kind: ItemKind,
    file_kind: FileKind,
    body: &Body,
    file_scope: &FileScope,
) -> BodyResolution {
    let in_test = file_kind == FileKind::Test || item_kind == ItemKind::Test;
    let is_component_like = matches!(
        item_kind,
        ItemKind::Component | ItemKind::Page | ItemKind::Layout | ItemKind::Store
    );

    let mut ctx = ResolveCtx::new(body, file_scope, in_test);

    // Push parameter scope.
    ctx.push_scope();
    for &(local_id, ty_id) in &body.params {
        ctx.resolve_type_ref(ty_id);
        ctx.declare_local(local_id);
    }

    // For component/page/layout/store bodies, pre-index body functions (seen by other body functions)
    // and all body declarations (seen by `head { ... }`, plus value order for Scope rule 5).
    if is_component_like {
        let root_stmts = &body.blocks[body.root].stmts;
        for (stmt_idx, &stmt_id) in root_stmts.iter().enumerate() {
            match &body.stmts[stmt_id] {
                Stmt::Value { local, .. } | Stmt::Ref { local, .. } | Stmt::Mount { local, .. } => {
                    let name = body.locals[*local].name.clone();
                    if !name.is_missing() {
                        ctx.body_all_decls.entry(name).or_insert(*local);
                        ctx.body_value_decl_order.insert(*local, stmt_idx);
                    }
                }
                Stmt::Function(ib_id) => {
                    if let Some(local) = body.inner[*ib_id].local {
                        let name = body.locals[local].name.clone();
                        if !name.is_missing() {
                            ctx.body_functions.entry(name.clone()).or_insert(local);
                            ctx.body_function_locals.insert(local);
                            ctx.body_all_decls.entry(name).or_insert(local);
                        }
                    }
                }
                Stmt::Effect { .. }
                | Stmt::Assign { .. }
                | Stmt::Expr(_)
                | Stmt::If { .. }
                | Stmt::For { .. }
                | Stmt::While { .. }
                | Stmt::Return(_)
                | Stmt::Break
                | Stmt::Continue
                | Stmt::AfterResponse(_)
                | Stmt::Markup(_)
                | Stmt::Head(_)
                | Stmt::Style(_)
                | Stmt::Assert(_)
                | Stmt::Mock { .. }
                | Stmt::Provide(_)
                | Stmt::Catch { .. }
                | Stmt::Missing => {}
            }
        }
    }

    ctx.resolve_block(body.root, is_component_like);

    // Check rule 5 (`docs/design.md:28717`): if a top-level initializer in a component/page/layout/store
    // calls a body function, every body local that function reads must be declared above the initializer!
    if is_component_like {
        ctx.check_initializer_body_function_reads(body.root);
    }

    ctx.pop_scope();
    ctx.out
}

/// Resolves a signature [`Body`] (`@reads(...)`, parameter defaults, record field defaults,
/// and field check arguments) enforcing Scope rules 6 & 7 (`F009`, `docs/design.md:28753-28760`).
#[must_use]
pub fn resolve_signature_body(
    item_kind: ItemKind,
    file_kind: FileKind,
    body: &Body,
    file_scope: &FileScope,
) -> BodyResolution {
    let in_test = file_kind == FileKind::Test || item_kind == ItemKind::Test;
    let mut ctx = ResolveCtx::new(body, file_scope, in_test);

    // Resolve all parameter/field type refs and check duplicate field names in records/collections.
    let mut seen_record_fields: BTreeMap<Name, LocalId> = BTreeMap::new();
    let is_record_like = matches!(item_kind, ItemKind::Record | ItemKind::Collection);
    for &(local_id, ty_id) in &body.params {
        ctx.resolve_type_ref(ty_id);
        if is_record_like {
            let name = body.locals[local_id].name.clone();
            if !name.is_missing() {
                if let Some(&prev) = seen_record_fields.get(&name) {
                    ctx.out.diagnostics.push(ResolveDiagnostic {
                        code: Code::F005,
                        anchor: ResolveAnchor::Local(local_id),
                        args: vec![Arg::Text(name.as_str().into())],
                        related_local: Some(prev),
                    });
                } else {
                    seen_record_fields.insert(name, local_id);
                }
            }
        }
    }

    // 1. Declaration-level attribute arguments see `file_scope` + declaration parameters.
    ctx.push_scope();
    for &(local_id, _) in &body.params {
        let name = body.locals[local_id].name.clone();
        if !name.is_missing() {
            ctx.current_scope_mut().declared.insert(name, local_id);
        }
    }
    for (_, args) in &body.signature_entries.attr_args {
        for arg in args {
            ctx.resolve_expr(arg.value);
        }
    }
    ctx.pop_scope();

    // 2. Field check attribute arguments see `file_scope` ONLY (`docs/design.md:28753`).
    for (_, _, args) in &body.signature_entries.field_attr_args {
        for arg in args {
            ctx.resolve_expr(arg.value);
        }
    }

    // 3. Parameter defaults (Scope rule 6) and Record/Collection field defaults (Scope rule 7):
    // each default sees ONLY earlier params/fields + `file_scope`; a second look in later
    // params/fields emits `F009` and resolves to that later local so no follow-on errors occur!
    let ordered_locals: Vec<(Name, LocalId)> = body
        .params
        .iter()
        .map(|&(loc, _)| (body.locals[loc].name.clone(), loc))
        .collect();

    let defaults = if is_record_like {
        &body.signature_entries.field_defaults
    } else {
        &body.signature_entries.param_defaults
    };

    for &(owner_local, default_expr) in defaults {
        let owner_pos = ordered_locals
            .iter()
            .position(|&(_, loc)| loc == owner_local)
            .unwrap_or(0);
        let earlier = &ordered_locals[..owner_pos];
        let later = &ordered_locals[owner_pos..];
        ctx.resolve_default_expr(default_expr, earlier, later);
    }

    ctx.out
}

/// Computes [`BodyKinds`] for a declaration's root body and every inner body
/// (`docs/design.md:28923`).
#[must_use]
pub fn compute_body_kinds(
    item_kind: ItemKind,
    file_kind: FileKind,
    body: &Body,
    resolution: &BodyResolution,
) -> BodyKinds {
    let root = if item_kind == ItemKind::Test || file_kind == FileKind::Test {
        BodyKind::Test
    } else if matches!(
        item_kind,
        ItemKind::Component | ItemKind::Page | ItemKind::Layout | ItemKind::Store
    ) {
        BodyKind::Lifetime
    } else {
        BodyKind::WaitedCalls
    };

    // Identify every lambda passed as the task argument of `action(...)` or `formFor(...)`.
    let mut task_lambdas: BTreeSet<InnerBodyId> = BTreeSet::new();
    for (_, expr) in body.exprs.iter() {
        if let Expr::Call { callee, args, .. } = expr
            && let Some(Resolution::Std(StdId {
                name: "action" | "formFor",
                kind: StdKind::Function,
            })) = resolution.expr_resolutions.get(callee)
        {
            for arg in args {
                if let Expr::Lambda(ib_id) = body.exprs[arg.value] {
                    task_lambdas.insert(ib_id);
                }
            }
        }
    }

    let mut inner = BTreeMap::new();
    for (ib_id, ib) in body.inner.iter() {
        let kind = if task_lambdas.contains(&ib_id) {
            BodyKind::WaitedCalls
        } else {
            match ib.origin {
                InnerBodyOrigin::EventHandlerLambda => BodyKind::Lifetime,
                InnerBodyOrigin::NestedFunction { .. } | InnerBodyOrigin::Lambda => root,
            }
        };
        inner.insert(ib_id, kind);
    }

    BodyKinds { root, inner }
}

#[derive(Default)]
pub(super) struct ScopeFrame {
    /// Names currently declared and visible in this scope.
    pub(super) declared: BTreeMap<Name, LocalId>,
    /// Names declared *later* in this same block (for `F006` "isn't declared yet").
    pub(super) upcoming: BTreeMap<Name, LocalId>,
}

pub(super) struct ResolveCtx<'a> {
    pub(super) body: &'a Body,
    pub(super) file_scope: &'a FileScope,
    pub(super) in_test: bool,
    pub(super) type_params: BTreeSet<Name>,
    pub(super) scopes: Vec<ScopeFrame>,
    pub(super) body_functions: BTreeMap<Name, LocalId>,
    pub(super) body_function_locals: BTreeSet<LocalId>,
    pub(super) body_all_decls: BTreeMap<Name, LocalId>,
    pub(super) body_value_decl_order: BTreeMap<LocalId, usize>,
    pub(super) in_body_function: bool,
    pub(super) in_head_block: bool,
    pub(super) current_recording_reads: Option<LocalId>,
    pub(super) fn_value_reads: BTreeMap<LocalId, Vec<LocalId>>,
    pub(super) fn_calls: BTreeMap<LocalId, Vec<LocalId>>,
    pub(super) later_default_locals: Vec<(Name, LocalId)>,
    pub(super) out: BodyResolution,
}

impl<'a> ResolveCtx<'a> {
    fn new(body: &'a Body, file_scope: &'a FileScope, in_test: bool) -> Self {
        Self {
            body,
            file_scope,
            in_test,
            type_params: body.type_params.iter().cloned().collect(),
            scopes: Vec::new(),
            body_functions: BTreeMap::new(),
            body_function_locals: BTreeSet::new(),
            body_all_decls: BTreeMap::new(),
            body_value_decl_order: BTreeMap::new(),
            in_body_function: false,
            in_head_block: false,
            current_recording_reads: None,
            fn_value_reads: BTreeMap::new(),
            fn_calls: BTreeMap::new(),
            later_default_locals: Vec::new(),
            out: BodyResolution::default(),
        }
    }

    pub(super) fn push_scope(&mut self) {
        self.scopes.push(ScopeFrame::default());
    }

    pub(super) fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    pub(super) fn current_scope_mut(&mut self) -> &mut ScopeFrame {
        self.scopes.last_mut().expect("at least one scope active")
    }

    pub(super) fn declare_local(&mut self, local_id: LocalId) {
        let name = self.body.locals[local_id].name.clone();
        if name.as_str() == "<missing>" || name.as_str() == "_" {
            return;
        }

        // Remove from current scope's `upcoming` set if present.
        if let Some(frame) = self.scopes.last_mut() {
            frame.upcoming.remove(&name);
        }

        // Walk outward through all active scopes and `file_scope` for redeclaration (`F005`).
        let mut already_declared: Option<Option<LocalId>> = None;
        for frame in self.scopes.iter().rev() {
            if let Some(&prev) = frame.declared.get(&name) {
                already_declared = Some(Some(prev));
                break;
            }
        }
        if already_declared.is_none() && self.file_scope.bindings.contains_key(&name) {
            already_declared = Some(None);
        }

        if let Some(prev_local) = already_declared {
            self.out.diagnostics.push(ResolveDiagnostic {
                code: Code::F005,
                anchor: ResolveAnchor::Local(local_id),
                args: vec![Arg::Text(name.as_str().into())],
                related_local: prev_local,
            });
        } else {
            // Standard library module names CAN be shadowed, but we record it for type checking!
            if is_std_module_name(name.as_str()) {
                self.out.shadowed_std_modules.insert(local_id, name.clone());
            }
            self.current_scope_mut().declared.insert(name, local_id);
        }
    }
}
