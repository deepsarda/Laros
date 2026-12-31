//! A variable that a line gives a value to and nothing makes, as in Python: `width = 5`. The error at the
//! first such line says how to make it (`F007`, or `S072` at the top of a file). From there on the name is there, so the lines below that
//! use it, or that give it another value, have no error of their own.
//!
//! And the other way round: a variable that's made a second time where a new value was meant (`F005`).

use laros_base::Name;
use laros_diagnostics::{
    Arg, Change, Diagnostic, Edit, Message, NoteId, Place,
    messages::{F005, F007, S072, S118},
};

use crate::body::{
    AssignOp, BinaryOp, Body, Expr, ExprId, LocalId, StmtId, TypeRef, TypeRefId, UnaryOp, ValueKind,
};
use crate::item_tree::ItemKind;
use crate::literal::Literal;

use super::ctx::{First, ResolveCtx};
use super::lookup::{self, Next};
use super::setup::head_of;
use super::{Resolution, ResolveAnchor};

/// How a variable with a first value is written: its type, and what kind it is.
#[derive(Debug, Clone, Copy)]
pub(super) struct Written {
    kind: ValueKind,
    ty: TypeRefId,
}

/// What an assignment gives a value to, `width` in `width = 5`, when that's a name alone.
#[derive(Debug, Clone, Copy)]
pub(super) struct Assigned {
    target: ExprId,
    value: ExprId,
    /// Whether it can make a variable once a type stands in front: it's a `=`, on a line of its own.
    can_make_one: bool,
}

/// What an example for a new variable has: a type, and a value of it.
#[derive(Debug, Clone, Copy)]
struct Example {
    ty: &'static str,
    value: &'static str,
}

const NUMBER: Example = Example {
    ty: "number",
    value: "0",
};

impl ResolveCtx<'_> {
    /// Resolves the assignment `stmt`: its `target`, then the `value` it gives that.
    pub(super) fn resolve_assignment(
        &mut self,
        stmt: StmtId,
        (target, op, value): (ExprId, AssignOp, ExprId),
    ) {
        let body = self.body;
        let place = lookup::Place::Target;
        self.caseless = head_of(body, target).map(|(head, _)| (head, place));
        if let Expr::Path(path) = &body.exprs[target] {
            let is_all = body.all_that_a_lambda_does.contains(&stmt);
            let is_in_a_store =
                self.at.item.kind == ItemKind::Store && !self.enclosing.is_done_soon;
            self.assigned = Some(Assigned {
                target,
                value,
                can_make_one: op == AssignOp::Assign && !is_all,
            });
            let errors_before = self.out.diagnostics.len();
            self.resolve_expr(target);
            if let Some(name) = path.segments.first()
                && self.scopes.refuses(name)
                && let Some(&error) = self.new_variables.get(name)
                && error < errors_before
            {
                let error = &mut self.out.diagnostics[error];
                error.edit = error.edit.take().map(changing);
            }
            self.assigned = None;
            let found = self.out.expr_resolutions.get(target);
            if is_in_a_store && !matches!(found, Some(Resolution::Unknown)) {
                self.report(S118::ToDo {}, ResolveAnchor::Stmt(stmt));
            }
        } else {
            self.resolve_expr(target);
        }
        self.resolve_whole(value);
    }

    /// Reports `name` at `at`, which an assignment gives a value to and nothing declares, and takes it as
    /// declared from here on.
    pub(super) fn report_new_variable(
        &mut self,
        name: &Name,
        assigned: Assigned,
        at: ResolveAnchor,
    ) {
        let told = told_by(self.body, assigned.value);
        let Example { ty, value } = told.unwrap_or(NUMBER);
        let item = self.at.item.kind;
        let holder = item.word().filter(|_| item.has_component_body());
        let is_of_the_file = item == ItemKind::Setup;
        let anchor = self.anchor(at);
        let shown = name.clone();
        let message: Message = if !assigned.can_make_one {
            let place = match holder {
                Some(_) if self.enclosing.is_in_an_effect => NoteId::OnALineAbove.into(),
                Some(holder) => NoteId::AtTheTopOfThe.with([holder]),
                None => NoteId::OnALineAbove.into(),
            };
            F007::VariableToChange {
                name: shown,
                r#where: place,
                r#type: ty,
                value,
            }
            .into()
        } else if is_of_the_file {
            S072::Variable {
                name: shown,
                r#type: ty,
                value,
            }
            .into()
        } else if let Some(kind) = holder.filter(|_| self.enclosing.is_in_an_effect) {
            if told.is_some() {
                F007::NewVariableInAnEffect {
                    name: shown,
                    r#type: ty,
                    value: Arg::Quote(self.anchor(ResolveAnchor::Expr(assigned.value))),
                    kind,
                }
                .into()
            } else {
                F007::NewVariableOfSomeTypeInAnEffect { name: shown, kind }.into()
            }
        } else if let Some(kind) = holder.filter(|_| self.enclosing.is_done_soon) {
            F007::NewVariableInAComponent {
                name: shown,
                r#type: ty,
                value,
                kind,
            }
            .into()
        } else {
            F007::NewVariable {
                name: shown,
                r#type: ty,
                value,
            }
            .into()
        };
        let mut error = Diagnostic::new(message, anchor.clone());
        if assigned.can_make_one && told.is_some() {
            let change = Change::Text {
                at: anchor,
                place: Place::Before,
                text: format!("{ty} "),
            };
            error.edit = Some(Edit {
                changes: Box::new([change]),
                safe: false,
            });
        }
        self.new_variables
            .insert(name.clone(), self.out.diagnostics.len());
        self.out.diagnostics.push(error);
        self.scopes.refuse(std::slice::from_ref(name));
    }

    /// The assignment whose target, a name alone, is at `at`.
    pub(super) fn assigned_at(&self, at: ResolveAnchor, next: Next<'_>) -> Option<Assigned> {
        self.assigned
            .filter(|assigned| next == Next::Other && at == ResolveAnchor::Expr(assigned.target))
    }

    /// Declares the variable `local` that the statement `stmt` makes, with a first value when it
    /// `has_value`. One whose name a variable of the same type has already may be meant to change that one.
    pub(super) fn declare_variable(
        &mut self,
        stmt: StmtId,
        local: LocalId,
        (kind, ty): (ValueKind, TypeRefId),
        has_value: bool,
    ) {
        let Some(first) = self.take_name(local) else {
            self.variables.insert(local, Written { kind, ty });
            return;
        };
        let error = self
            .changes_first(stmt, local, Written { kind, ty }, &first)
            .filter(|_| has_value)
            .unwrap_or_else(|| {
                let message = self.already_declared(local, &first);
                Diagnostic::new(message, self.anchor(ResolveAnchor::Local(local)))
            });
        self.out.diagnostics.push(error);
    }

    /// The error at `again`, made by `stmt`, where it could give `first` a new value: that one is a
    /// variable of the same type, and the line stands where one can be given.
    fn changes_first(
        &self,
        stmt: StmtId,
        again: LocalId,
        written: Written,
        first: &First,
    ) -> Option<Diagnostic> {
        let &First::Local(first) = first else {
            return None;
        };
        let made = *self.variables.get(&first)?;
        let can_change = |kind| matches!(kind, ValueKind::Const | ValueKind::Mut);
        if !can_change(made.kind)
            || !can_change(written.kind)
            || self.root.by_local.contains_key(&again)
            || !is_same_type(self.body, made.ty, written.ty)
        {
            return None;
        }
        let name = &self.body.locals[again].name;
        let message = F005::Variable {
            name: name.clone(),
            first: self.local_declared(first),
        };
        let without_type = Change::Text {
            at: self.anchor(ResolveAnchor::StmtHead(stmt)),
            place: Place::Replace,
            text: name.as_str().to_owned(),
        };
        let with_mut = (made.kind == ValueKind::Const).then(|| Change::Text {
            at: self.anchor(ResolveAnchor::TypeRef(made.ty)),
            place: Place::Before,
            text: String::from("mut "),
        });
        let edit = Edit {
            changes: with_mut.into_iter().chain([without_type]).collect(),
            safe: false,
        };
        let at = self.anchor(ResolveAnchor::Local(again));
        Some(Diagnostic::new(message, at).with_edit(edit))
    }
}

/// `edit`, which writes a type in front of a new variable, with the `mut` that one needs which gets
/// another value further down.
fn changing(edit: Edit) -> Edit {
    let mut changes = edit.changes;
    for change in &mut changes {
        if let Change::Text { text, .. } = change
            && !text.starts_with("mut ")
        {
            text.insert_str(0, "mut ");
        }
    }
    Edit { changes, ..edit }
}

/// The type that `value` shows, with a value of it for an example: that of a number, a text, `true`,
/// `false`, or a question with a yes or no as its answer, like `width > 100`.
fn told_by(body: &Body, value: ExprId) -> Option<Example> {
    let is_number = |value: ExprId| matches!(body.exprs[value], Expr::Lit(Literal::Number(_)));
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "no other value shows its type by itself"
    )]
    match &body.exprs[value] {
        Expr::Lit(Literal::Number(_)) => Some(NUMBER),
        Expr::Unary { operand, .. } if is_number(*operand) => Some(NUMBER),
        Expr::Lit(Literal::String(_)) | Expr::Str { tag: None, .. } => Some(Example {
            ty: "string",
            value: "\"tea\"",
        }),
        Expr::Lit(Literal::Bool(_))
        | Expr::Is { .. }
        | Expr::Unary {
            op: UnaryOp::Not, ..
        }
        | Expr::Binary {
            op:
                BinaryOp::Lt
                | BinaryOp::Le
                | BinaryOp::Gt
                | BinaryOp::Ge
                | BinaryOp::Eq
                | BinaryOp::Ne
                | BinaryOp::And
                | BinaryOp::Or,
            ..
        } => Some(Example {
            ty: "boolean",
            value: "false",
        }),
        _ => None,
    }
}

/// Whether the types `one` and `other` have the same name, as far as they have one.
fn is_same_type(body: &Body, one: TypeRefId, other: TypeRefId) -> bool {
    match (&body.types[one], &body.types[other]) {
        (TypeRef::Named { path, .. }, TypeRef::Named { path: other, .. }) => path == other,
        _ => false,
    }
}
