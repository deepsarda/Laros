//! Name lookup rules, forward-reference checks (Scope rule 5), default-expression scope
//! (Scope rules 6 & 7), built-in / replaced JS checks, and nearest-name suggestions.

use std::collections::BTreeSet;

use laros_base::Name;
use laros_diagnostics::{Arg, Code, nearest_name};

use crate::body::{
    AttrPart, AttrValue, BlockId, ElementId, ElseBranch, Expr, ExprId, LocalId, MarkupChild,
    MatchArmBody, Stmt, StrPart, TypeRefId,
};
use crate::scope::FileBinding;
use crate::std_lib::{all_std_names, lookup_replaced_js_builtin, lookup_std};

use super::{Resolution, ResolveAnchor, ResolveCtx, ResolveDiagnostic};

impl ResolveCtx<'_> {
    pub(super) fn lookup_value_name(&mut self, name: &Name, anchor: ResolveAnchor) -> Resolution {
        if name.as_str().is_empty() || name.as_str() == "<missing>" {
            return Resolution::Unknown;
        }

        // 1. Walk outward through active lexical scopes (`declared` first, checking `upcoming` for F006).
        let mut upcoming_match: Option<LocalId> = None;
        for frame in self.scopes.iter().rev() {
            if let Some(&loc) = frame.declared.get(name) {
                return Resolution::Local(loc);
            }
            if upcoming_match.is_none()
                && let Some(&up) = frame.upcoming.get(name)
            {
                upcoming_match = Some(up);
            }
        }

        // 2. Forward-reference exception #1: inside a body function, see all body functions!
        if self.in_body_function
            && let Some(&fn_loc) = self.body_functions.get(name)
        {
            return Resolution::Local(fn_loc);
        }

        // 3. Forward-reference exception #2: inside `head { ... }`, see every declaration of the body!
        if self.in_head_block
            && let Some(&loc) = self.body_all_decls.get(name)
        {
            return Resolution::Local(loc);
        }

        // 4. If declared *below* this use in an enclosing block -> F006 ("isn't declared yet").
        if let Some(decl_loc) = upcoming_match {
            self.out.diagnostics.push(ResolveDiagnostic {
                code: Code::F006,
                anchor,
                args: vec![Arg::Text(name.as_str().into())],
                related_local: Some(decl_loc),
            });
            return Resolution::Local(decl_loc);
        }

        // 4b. Parameter/field default second look: if `name` is a later parameter or field -> F009
        // and still resolve to that local so no follow-on errors occur (`docs/design.md:28755`).
        if let Some((_, later_loc)) = self.later_default_locals.iter().find(|(n, _)| n == name) {
            let later_loc = *later_loc;
            self.out.diagnostics.push(ResolveDiagnostic {
                code: Code::F009,
                anchor,
                args: vec![Arg::Text(name.as_str().into())],
                related_local: Some(later_loc),
            });
            return Resolution::Local(later_loc);
        }

        // 5. File scope (top-level declarations and imports).
        if let Some(binding) = self.file_scope.bindings.get(name) {
            return binding_to_resolution(binding);
        }

        // 6. Standard library (modules, project modules, types, functions, and test helpers in tests).
        if let Some(std_id) = lookup_std(name.as_str(), self.in_test) {
            return Resolution::Std(std_id);
        }

        // 7. Replaced JavaScript built-ins (`Math`, `Date`, `JSON`, `console`, `fetch`, `setTimeout`, ... -> F008).
        if let Some(replacement) = lookup_replaced_js_builtin(name.as_str()) {
            self.out.diagnostics.push(ResolveDiagnostic {
                code: Code::F008,
                anchor,
                args: vec![
                    Arg::Text(name.as_str().into()),
                    Arg::Text(replacement.into()),
                ],
                related_local: None,
            });
            return Resolution::Unknown;
        }

        // 8. Capitalized name that is no type in scope -> CaseWaiting (`docs/design.md:28766`).
        if name.is_capitalized() {
            return Resolution::CaseWaiting;
        }

        // 9. Unknown name -> single F007 diagnostic with nearest-name suggestion.
        let fix = self.unknown_name_fix(name.as_str());
        self.out.diagnostics.push(ResolveDiagnostic {
            code: Code::F007,
            anchor,
            args: vec![Arg::Text(name.as_str().into()), Arg::Text(fix.into())],
            related_local: None,
        });
        Resolution::Unknown
    }

    pub(super) fn lookup_case_or_type(&self, name: &Name) -> Resolution {
        if let Some(binding) = self.file_scope.bindings.get(name) {
            return binding_to_resolution(binding);
        }
        if let Some(std_id) = lookup_std(name.as_str(), self.in_test) {
            return Resolution::Std(std_id);
        }
        Resolution::CaseWaiting
    }

    pub(super) fn lookup_component_name(&mut self, name: &Name, el_id: ElementId) -> Resolution {
        if let Some(binding) = self.file_scope.bindings.get(name) {
            return binding_to_resolution(binding);
        }
        if let Some(std_id) = lookup_std(name.as_str(), self.in_test) {
            return Resolution::Std(std_id);
        }
        let fix = self.unknown_name_fix(name.as_str());
        self.out.diagnostics.push(ResolveDiagnostic {
            code: Code::F007,
            anchor: ResolveAnchor::Element(el_id),
            args: vec![Arg::Text(name.as_str().into()), Arg::Text(fix.into())],
            related_local: None,
        });
        Resolution::Unknown
    }

    pub(super) fn lookup_type_name(&mut self, name: &Name, ty_id: TypeRefId) -> Resolution {
        if name.as_str().is_empty() || name.is_missing() {
            return Resolution::Unknown;
        }
        if name.as_str() == "Self" {
            return Resolution::SelfType;
        }
        if self.type_params.contains(name) {
            return Resolution::TypeParam(name.clone());
        }
        if let Some(binding) = self.file_scope.bindings.get(name) {
            return binding_to_resolution(binding);
        }
        if let Some(std_id) = lookup_std(name.as_str(), self.in_test) {
            return Resolution::Std(std_id);
        }
        if let Some(replacement) = lookup_replaced_js_builtin(name.as_str()) {
            self.out.diagnostics.push(ResolveDiagnostic {
                code: Code::F008,
                anchor: ResolveAnchor::TypeRef(ty_id),
                args: vec![
                    Arg::Text(name.as_str().into()),
                    Arg::Text(replacement.into()),
                ],
                related_local: None,
            });
            return Resolution::Unknown;
        }
        let fix = self.unknown_name_fix(name.as_str());
        self.out.diagnostics.push(ResolveDiagnostic {
            code: Code::F007,
            anchor: ResolveAnchor::TypeRef(ty_id),
            args: vec![Arg::Text(name.as_str().into()), Arg::Text(fix.into())],
            related_local: None,
        });
        Resolution::Unknown
    }

    pub(super) fn resolve_default_expr(
        &mut self,
        expr_id: ExprId,
        earlier: &[(Name, LocalId)],
        later: &[(Name, LocalId)],
    ) {
        self.push_scope();
        for (name, loc) in earlier {
            if name.as_str() != "<missing>" {
                self.current_scope_mut().declared.insert(name.clone(), *loc);
            }
        }
        let prev_later = std::mem::replace(&mut self.later_default_locals, later.to_vec());
        self.resolve_expr(expr_id);
        self.later_default_locals = prev_later;
        self.pop_scope();
    }

    pub(super) fn check_initializer_body_function_reads(&mut self, root_block: BlockId) {
        let stmts = &self.body.blocks[root_block].stmts;
        for (stmt_idx, &stmt_id) in stmts.iter().enumerate() {
            match self.body.stmts[stmt_id] {
                Stmt::Value {
                    init: Some(init_expr),
                    ..
                }
                | Stmt::Mount {
                    init: init_expr, ..
                } => {
                    self.check_expr_for_body_fn_calls(init_expr, stmt_idx);
                }
                Stmt::Value { init: None, .. }
                | Stmt::Ref { .. }
                | Stmt::Effect { .. }
                | Stmt::Function(_)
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

    fn transitive_value_reads(&self, root_fn: LocalId) -> BTreeSet<LocalId> {
        let mut reads = BTreeSet::new();
        let mut visited_fns = BTreeSet::new();
        let mut stack = vec![root_fn];
        while let Some(f) = stack.pop() {
            if !visited_fns.insert(f) {
                continue;
            }
            if let Some(direct) = self.fn_value_reads.get(&f) {
                reads.extend(direct.iter().copied());
            }
            if let Some(callees) = self.fn_calls.get(&f) {
                stack.extend(callees.iter().copied());
            }
        }
        reads
    }

    fn check_expr_for_body_fn_calls(&mut self, expr_id: ExprId, init_stmt_idx: usize) {
        laros_base::maybe_grow(|| match &self.body.exprs[expr_id] {
            Expr::Call { callee, args, .. } => {
                if let Some(Resolution::Local(fn_loc)) = self.out.expr_resolutions.get(callee)
                    && self.body_function_locals.contains(fn_loc)
                {
                    let reads = self.transitive_value_reads(*fn_loc);
                    for read_loc in reads {
                        if let Some(&read_decl_idx) = self.body_value_decl_order.get(&read_loc)
                            && read_decl_idx > init_stmt_idx
                        {
                            let read_name = self.body.locals[read_loc].name.as_str();
                            self.out.diagnostics.push(ResolveDiagnostic {
                                code: Code::F006,
                                anchor: ResolveAnchor::Expr(expr_id),
                                args: vec![Arg::Text(read_name.into())],
                                related_local: Some(read_loc),
                            });
                        }
                    }
                }
                self.check_expr_for_body_fn_calls(*callee, init_stmt_idx);
                for a in args {
                    self.check_expr_for_body_fn_calls(a.value, init_stmt_idx);
                }
            }
            Expr::Binary { lhs, rhs, .. } => {
                self.check_expr_for_body_fn_calls(*lhs, init_stmt_idx);
                self.check_expr_for_body_fn_calls(*rhs, init_stmt_idx);
            }
            Expr::Unary { operand, .. } | Expr::Try(operand) => {
                self.check_expr_for_body_fn_calls(*operand, init_stmt_idx);
            }
            Expr::Field { base, .. } => self.check_expr_for_body_fn_calls(*base, init_stmt_idx),
            Expr::Index { base, index } => {
                self.check_expr_for_body_fn_calls(*base, init_stmt_idx);
                self.check_expr_for_body_fn_calls(*index, init_stmt_idx);
            }
            Expr::Is { value, .. } => self.check_expr_for_body_fn_calls(*value, init_stmt_idx),
            Expr::If {
                cond,
                then_expr,
                else_expr,
            } => {
                self.check_expr_for_body_fn_calls(*cond, init_stmt_idx);
                self.check_expr_for_body_fn_calls(*then_expr, init_stmt_idx);
                self.check_expr_for_body_fn_calls(*else_expr, init_stmt_idx);
            }
            Expr::Match { value, arms, .. } => {
                self.check_expr_for_body_fn_calls(*value, init_stmt_idx);
                for arm in arms {
                    match arm.body {
                        MatchArmBody::Expr(e) => {
                            self.check_expr_for_body_fn_calls(e, init_stmt_idx);
                        }
                        MatchArmBody::Block(b) => {
                            self.check_block_for_body_fn_calls(b, init_stmt_idx);
                        }
                    }
                }
            }
            Expr::Block(b) => self.check_block_for_body_fn_calls(*b, init_stmt_idx),
            Expr::List(items) => {
                for &e in items {
                    self.check_expr_for_body_fn_calls(e, init_stmt_idx);
                }
            }
            Expr::Map(entries) => {
                for &(k, v) in entries {
                    self.check_expr_for_body_fn_calls(k, init_stmt_idx);
                    self.check_expr_for_body_fn_calls(v, init_stmt_idx);
                }
            }
            Expr::Record { fields, .. } | Expr::Braces(fields) => {
                for &(_, v) in fields {
                    self.check_expr_for_body_fn_calls(v, init_stmt_idx);
                }
            }
            Expr::Str { parts, tag } => {
                if let Some(t) = tag {
                    self.check_expr_for_body_fn_calls(*t, init_stmt_idx);
                }
                for p in parts {
                    if let StrPart::Interp(e) = p {
                        self.check_expr_for_body_fn_calls(*e, init_stmt_idx);
                    }
                }
            }
            Expr::Element(el_id) => self.check_element_for_body_fn_calls(*el_id, init_stmt_idx),
            Expr::Raise(Some(e)) => self.check_expr_for_body_fn_calls(*e, init_stmt_idx),
            // Lambdas and timers run later (not synchronously during initializer evaluation).
            Expr::Lambda(_)
            | Expr::Timer { .. }
            | Expr::Raise(None)
            | Expr::Missing
            | Expr::Path(_)
            | Expr::Lit(_)
            | Expr::EmptyBraces
            | Expr::NotFound
            | Expr::Nothing
            | Expr::Null
            | Expr::SelfValue => {}
        });
    }

    fn check_block_for_body_fn_calls(&mut self, block_id: BlockId, init_stmt_idx: usize) {
        for &s in &self.body.blocks[block_id].stmts {
            match &self.body.stmts[s] {
                Stmt::Value { init: Some(e), .. }
                | Stmt::Mount { init: e, .. }
                | Stmt::Expr(e)
                | Stmt::Return(Some(e))
                | Stmt::Assert(e)
                | Stmt::Provide(e) => self.check_expr_for_body_fn_calls(*e, init_stmt_idx),
                Stmt::Assign { target, value, .. } => {
                    self.check_expr_for_body_fn_calls(*target, init_stmt_idx);
                    self.check_expr_for_body_fn_calls(*value, init_stmt_idx);
                }
                Stmt::If {
                    cond,
                    then_block,
                    else_branch,
                } => {
                    self.check_expr_for_body_fn_calls(*cond, init_stmt_idx);
                    self.check_block_for_body_fn_calls(*then_block, init_stmt_idx);
                    if let Some(ElseBranch::Block(b)) = else_branch {
                        self.check_block_for_body_fn_calls(*b, init_stmt_idx);
                    }
                }
                Stmt::Markup(el_id) => self.check_element_for_body_fn_calls(*el_id, init_stmt_idx),
                Stmt::Value { init: None, .. }
                | Stmt::Ref { .. }
                | Stmt::Effect { .. }
                | Stmt::Function(_)
                | Stmt::For { .. }
                | Stmt::While { .. }
                | Stmt::Return(None)
                | Stmt::Break
                | Stmt::Continue
                | Stmt::AfterResponse(_)
                | Stmt::Head(_)
                | Stmt::Style(_)
                | Stmt::Mock { .. }
                | Stmt::Catch { .. }
                | Stmt::Missing => {}
            }
        }
    }

    fn check_element_for_body_fn_calls(&mut self, el_id: ElementId, init_stmt_idx: usize) {
        let el = &self.body.elements[el_id];
        for attr in &el.attrs {
            match &attr.value {
                AttrValue::Value(e) => self.check_expr_for_body_fn_calls(*e, init_stmt_idx),
                AttrValue::TextWithHoles(parts) => {
                    for p in parts {
                        if let AttrPart::Hole(e) = p {
                            self.check_expr_for_body_fn_calls(*e, init_stmt_idx);
                        }
                    }
                }
                AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => {}
            }
        }
        for child in &el.children {
            match child {
                MarkupChild::Element(c) => self.check_element_for_body_fn_calls(*c, init_stmt_idx),
                MarkupChild::Insertion(e) => self.check_expr_for_body_fn_calls(*e, init_stmt_idx),
                MarkupChild::Stmt(_) | MarkupChild::Text(_) => {}
            }
        }
    }

    fn unknown_name_fix(&self, name: &str) -> String {
        let mut candidates: Vec<&str> = Vec::new();
        for frame in &self.scopes {
            for k in frame.declared.keys() {
                candidates.push(k.as_str());
            }
        }
        for k in self.file_scope.bindings.keys() {
            candidates.push(k.as_str());
        }
        candidates.extend(all_std_names(self.in_test));

        if let Some(suggestion) = nearest_name(name, candidates) {
            format!("Did you mean `{suggestion}`?")
        } else {
            String::from("Check the spelling, or declare/import this name.")
        }
    }
}

fn binding_to_resolution(binding: &FileBinding) -> Resolution {
    match binding {
        FileBinding::LocalItem(key) | FileBinding::ImportedItem(key) => {
            Resolution::Item(key.clone())
        }
        FileBinding::ImportError => Resolution::Unknown,
        other @ (FileBinding::ImportedNamespace { .. }
        | FileBinding::BindingFileExport { .. }
        | FileBinding::PackageImport { .. }
        | FileBinding::Asset { .. }) => Resolution::External(other.clone()),
    }
}
