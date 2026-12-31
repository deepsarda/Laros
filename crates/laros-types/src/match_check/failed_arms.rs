//! The lints of a `Failed` arm: `failedArmDoesNothing`, `failedArmRaisesGaveUp` and `runInFailedArm` (API reference
//! → 20.3 Diagnostics, Lints).

use laros_base::Name;
use laros_diagnostics::messages::{R003, R004, R005};
use laros_diagnostics::{Anchor, Arg, BodyNode, BodyRef, Diagnostic, Edit, ItemPart, Message};
use laros_hir::visit::{BodyVisitor, walk_expr};
use laros_hir::{
    Body, BodyResolution, Expr, ExprId, LocalId, MatchArm, MatchArmBody, Pat, PatId, Resolution,
    StdId, Stmt,
};

use crate::decl::{DeclDb, ItemSignatureKind, Runs};
use crate::fits::password_in;
use crate::ty::Ty;

/// What a `match` is in: its body, and what's known of it.
pub(super) struct In<'a> {
    pub db: &'a dyn DeclDb,
    pub at: BodyRef,
    pub body: &'a Body,
    pub res: &'a BodyResolution,
}

/// The `status` of an action or a form whose failed run can be sent again.
struct Save {
    /// What it's called: `add`, `form`.
    action: Name,
    /// What stands between the parentheses of its `retry`: the value that `for` takes, where there's one.
    group: String,
}

impl Save {
    fn retry(&self) -> String {
        format!("{}.retry({})", self.action.as_str(), self.group)
    }
}

/// The warnings of the `Failed` arms of one `match` of the live value `value`, whose type is `ty`.
pub(super) fn check(at: &In<'_>, ty: &Ty, value: ExprId, arms: &[MatchArm]) -> Vec<Diagnostic> {
    let ty = if let Ty::Nullable(inner) = ty {
        inner
    } else {
        ty
    };
    let Ty::Adt(adt) = ty else {
        return Vec::new();
    };
    if !adt.def.is_std_named("Async") && !adt.def.is_std_named("Stream") {
        return Vec::new();
    }
    let save = at.save(value);
    let mut out = Vec::new();
    let mut names_gave_up = false;
    for arm in arms {
        let Some(args) = at.failed(arm.pat) else {
            continue;
        };
        let error = args.first().map(|&pat| &at.body.pats[pat]);
        let takes_every = args.iter().all(|&pat| {
            matches!(
                at.body.pats[pat],
                Pat::Wildcard | Pat::Bind(_) | Pat::Typed { .. }
            )
        });
        let shown = if let MatchArmBody::Expr(expr) = arm.body {
            Some((expr, &at.body.exprs[expr]))
        } else {
            None
        };
        if takes_every && matches!(shown, Some((_, Expr::Nothing))) {
            let message: Message = match &save {
                Some(save) => R003::Save {
                    retry: Arg::Text(save.retry().into()),
                }
                .into(),
                None => R003::Read {}.into(),
            };
            let node = BodyNode::Pat(arm.pat.into_raw());
            out.push(at.warning(Diagnostic::new(message, at.anchor(node))));
        }
        let gave_up = matches!(error, Some(Pat::Case { path, .. })
            if path.segments.last().is_some_and(|it| it.as_str() == "GaveUp"));
        if let Some(save) = &save
            && (takes_every || gave_up)
            && !names_gave_up
            && let Some((raise, Expr::Raise(raised))) = shown
            && raised.is_none_or(|it| at.is_bound(it, args.first()))
        {
            let retry = Arg::Text(save.retry().into());
            let node = BodyNode::Expr(raise.into_raw());
            out.push(at.warning(Diagnostic::new(R004 { retry }, at.anchor(node))));
        }
        names_gave_up |= gave_up;
        if let Some(save) = &save {
            at.runs_again(save, args.get(1), &arm.body, &mut out);
        }
    }
    out
}

/// The expressions of an arm, in the order they're written.
struct Exprs(Vec<ExprId>);

impl BodyVisitor for Exprs {
    fn visit_expr(&mut self, body: &Body, expr: ExprId) {
        self.0.push(expr);
        walk_expr(self, body, expr);
    }
}

impl In<'_> {
    /// The patterns in the parentheses of `pat`, if it's a `Failed`.
    fn failed(&self, pat: PatId) -> Option<&[PatId]> {
        let Pat::Case { path, args } = &self.body.pats[pat] else {
            return None;
        };
        let is_failed = path.segments.last()?.as_str() == "Failed";
        is_failed.then(|| args.as_deref().unwrap_or_default())
    }

    fn local(&self, expr: ExprId) -> Option<LocalId> {
        let is_path = matches!(self.body.exprs[expr], Expr::Path(_));
        match self.res.expr_resolutions.get(expr) {
            Some(Resolution::Local(local)) if is_path => Some(*local),
            _ => None,
        }
    }

    /// Whether `expr` is the name that the pattern `pat` gives.
    fn is_bound(&self, expr: ExprId, pat: Option<&PatId>) -> bool {
        pat.is_some_and(|&pat| match self.body.pats[pat] {
            Pat::Bind(local) | Pat::Typed { local, .. } => self.local(expr) == Some(local),
            Pat::Missing
            | Pat::Wildcard
            | Pat::Case { .. }
            | Pat::Lit(_)
            | Pat::Null
            | Pat::Or(_) => false,
        })
    }

    /// `value` as `add.status` or `add.for(id)`, where `add` is an action or a form over an `expose` function with no
    /// `Password` in its input. Only such a run can be sent again.
    fn save(&self, value: ExprId) -> Option<Save> {
        let (of, group) = if let Expr::Field { base, name, .. } = &self.body.exprs[value] {
            (name.as_str() == "status").then_some((*base, String::new()))?
        } else if let Expr::Call { callee, args, .. } = &self.body.exprs[value]
            && let Expr::Field { base, name, .. } = &self.body.exprs[*callee]
            && name.as_str() == "for"
        {
            (*base, self.written(args.first()?.value))
        } else {
            return None;
        };
        let local = self.local(of)?;
        let init = self.body.stmts.iter().find_map(|(_, stmt)| {
            if let Stmt::Value {
                local: declared,
                init,
                ..
            } = stmt
                && *declared == local
            {
                *init
            } else {
                None
            }
        })?;
        let Expr::Call { callee, args, .. } = &self.body.exprs[init] else {
            return None;
        };
        let Some(Resolution::Std(helper)) = self.res.expr_resolutions.get(*callee) else {
            return None;
        };
        if *helper != StdId::ACTION && *helper != StdId::FORM_FOR {
            return None;
        }
        let Some(Resolution::Item(key)) = self.res.expr_resolutions.get(args.first()?.value) else {
            return None;
        };
        let signature = self.db.signature(key);
        let ItemSignatureKind::Function(function) = &signature.kind else {
            return None;
        };
        let can_send_again = function.runs == Runs::Exposed
            && function
                .params
                .iter()
                .all(|param| password_in(self.db, &param.ty).is_none());
        can_send_again.then(|| Save {
            action: self.body.locals[local].name.clone(),
            group,
        })
    }

    /// A name or a field as it's written, `todo.id`, and `…` for anything longer.
    fn written(&self, expr: ExprId) -> String {
        if let Expr::Path(path) = &self.body.exprs[expr] {
            let segments: Vec<&str> = path.segments.iter().map(Name::as_str).collect();
            segments.join(".")
        } else if let Expr::Field { base, name, .. } = &self.body.exprs[expr] {
            format!("{}.{}", self.written(*base), name.as_str())
        } else {
            "…".to_owned()
        }
    }

    /// Warns of `add.run(f.input)` in the arm, where `f` is what `facts` names: the failed run.
    fn runs_again(
        &self,
        save: &Save,
        facts: Option<&PatId>,
        arm: &MatchArmBody,
        out: &mut Vec<Diagnostic>,
    ) {
        let mut exprs = Exprs(Vec::new());
        match *arm {
            MatchArmBody::Expr(expr) => exprs.visit_expr(self.body, expr),
            MatchArmBody::Block(block) => exprs.visit_block(self.body, block),
        }
        for call in exprs.0 {
            let Expr::Call { callee, args, .. } = &self.body.exprs[call] else {
                continue;
            };
            let [input] = &args[..] else {
                continue;
            };
            let Expr::Field { base, name, .. } = &self.body.exprs[*callee] else {
                continue;
            };
            let Expr::Field {
                base: run_of,
                name: field,
                ..
            } = &self.body.exprs[input.value]
            else {
                continue;
            };
            let of_this_action = self
                .local(*base)
                .is_some_and(|it| self.body.locals[it].name == save.action);
            if name.as_str() != "run"
                || !of_this_action
                || field.as_str() != "input"
                || !self.is_bound(*run_of, facts)
            {
                continue;
            }
            let run = format!(
                "{}.run({}.input)",
                save.action.as_str(),
                self.written(*run_of)
            );
            let message = R005 {
                run: Arg::Text(run.into()),
                retry: Arg::Text(save.retry().into()),
            };
            let at = self.anchor(BodyNode::Expr(call.into_raw()));
            let edit = Edit::unsafe_replace(at.clone(), save.retry());
            out.push(self.warning(Diagnostic::new(message, at).with_edit(edit)));
        }
    }

    fn anchor(&self, node: BodyNode) -> Anchor {
        Anchor::Body {
            body: self.at.clone(),
            node,
        }
    }

    fn warning(&self, warning: Diagnostic) -> Diagnostic {
        warning.with_allow_on(Anchor::Item {
            item: self.at.item.clone(),
            part: ItemPart::Name,
        })
    }
}
