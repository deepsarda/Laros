//! The root declarations of a component, page, layout or store body, and the initializer-order
//! check over them (`F010`, `F013`; Components, pages and layouts → The body, rule 4).
//!
//! Every declaration of such a body is set in written order before any of its markup is
//! evaluated (rule 3), and its functions see each other in any order (rule 4). So an
//! initializer that calls a function runs it *then*: every value the function reads, itself or
//! through the functions it calls, must be declared above that initializer. Markup, handlers,
//! effects, timers and `mount` initializers (which run at the first render, once every value is
//! set) are no initializers and never start a chain.
//!
//! What "reads" means follows what runs when a function runs: its own code, and lambdas and
//! functions it hands straight to a call (which may call them then). A function declared inside
//! it runs only when called, so its reads count through the calls of it; a lambda or function
//! it keeps or returns, a handler and a timer's block run later, so their reads never count.
//!
//! A constant set directly to a lambda or to a function's name is treated like that function
//! (Effects and contexts → Functions as values, rule 1): a call of `compute`, after
//! `() => number compute = total`, runs `total`. So it's a use site of its own, and a step of the
//! chain an error names. At the body's root it's a value too, which must be set before it's called.
//!
//! The check is linear in the body for code that breaks no rule: each function's furthest read
//! is worked out once over the call graph ([`CallGraph`]), and only an initializer that can
//! reach a value declared below it walks the calls, to name the chain.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;
use laros_diagnostics::{
    Arg, Diagnostic, NoteId,
    messages::{F010, F013},
};

use crate::body::{Body, Expr, ExprId, LocalId, Stmt};

use super::ResolveAnchor;
use super::call_graph::CallGraph;
use super::ctx::{Enclosing, ResolveCtx};
use super::lookup::Next;

/// What a statement declares, if anything: the one place that knows which statements declare
/// a name in their block.
pub(super) fn declared_local(body: &Body, stmt: &Stmt) -> Option<(LocalId, DeclKind)> {
    match stmt {
        Stmt::Value { local, .. } | Stmt::Ref { local, .. } | Stmt::Mount { local, .. } => {
            Some((*local, DeclKind::Value))
        }
        Stmt::Function(ib_id) => body.inner[*ib_id]
            .local
            .map(|local| (local, DeclKind::Function)),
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
        | Stmt::Setting { .. }
        | Stmt::EnvDefault { .. }
        | Stmt::Catch { .. }
        | Stmt::Refused(_)
        | Stmt::Missing => None,
    }
}

/// How a path expression is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PathUse {
    /// Called, or handed straight to a call that may call it: a function it names runs now.
    Run,
    /// Any other use, like a value kept in a record or returned: a function it names runs
    /// later, when something calls it, like a kept lambda.
    Refer,
    /// All of the first value of this constant: a function it names runs where the constant is
    /// called. Anything else is a [`PathUse::Refer`].
    FirstValueOf(LocalId),
    /// A key of braces that may be an npm package's object, whose fields' names use nothing. In a
    /// map it's a [`PathUse::Refer`].
    KeyOrField,
}

/// Whether a declaration holds a value (`mut`, `derived`, `ref`, `mount`, a constant, ...) or
/// is a function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DeclKind {
    Value,
    Function,
}

/// One root declaration: its written position among the body's root statements, and its kind.
#[derive(Debug, Clone, Copy)]
pub(super) struct RootDecl {
    pub(super) index: usize,
    pub(super) kind: DeclKind,
}

/// The root declarations of a component-like body, indexed before resolution starts.
#[derive(Debug, Default)]
pub(super) struct RootDecls {
    /// Every root declaration, by local.
    pub(super) by_local: BTreeMap<LocalId, RootDecl>,
    /// The body's functions by name (seen in any order from inside a body function).
    pub(super) functions: BTreeMap<Name, LocalId>,
    /// Every declaration by name (seen from `head`).
    pub(super) all: BTreeMap<Name, LocalId>,
    /// Whether one of the functions lost its name to an error.
    pub(super) lost_function: bool,
    /// Whether any of the declarations did.
    pub(super) lost_any: bool,
}

impl RootDecls {
    pub(super) fn index(body: &Body) -> Self {
        let mut decls = Self::default();
        for (index, &stmt_id) in body.blocks[body.root].stmts.iter().enumerate() {
            let Some((local, kind)) = declared_local(body, &body.stmts[stmt_id]) else {
                continue;
            };
            decls.by_local.insert(local, RootDecl { index, kind });
            let name = body.locals[local].name.clone();
            if name.is_missing() {
                decls.lost_any = true;
                decls.lost_function |= kind == DeclKind::Function;
                continue;
            }
            if kind == DeclKind::Function {
                decls.functions.entry(name.clone()).or_insert(local);
            }
            decls.all.entry(name).or_insert(local);
        }
        decls
    }
}

/// Code whose reads the initializer-order check records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum UseSite {
    /// The initializer of the root value declaring this local.
    Initializer(LocalId),
    /// The function declaring this local, a root one or one nested in recorded code, with
    /// everything in it that runs when it runs; or the constant that is one by another name.
    Function(LocalId),
}

/// A root declaration, or a function nested in recorded code, used at an expression.
#[derive(Debug, Clone, Copy)]
pub(super) struct Use {
    pub(super) local: LocalId,
    pub(super) at: ExprId,
    /// Whether the function that `local` is, or that it's set to, runs there.
    pub(super) runs: bool,
    /// Whether it's a [`PathUse::KeyOrField`], so only type checking tells whether it's a use.
    pub(super) may_be_a_field: bool,
}

/// What each [`UseSite`] uses, in resolution (written) order, and the functions nested in
/// recorded code (a call of one runs its body, like a call of a root function).
#[derive(Debug, Default)]
pub(super) struct InitUses {
    by_site: BTreeMap<UseSite, Vec<Use>>,
    nested_functions: BTreeSet<LocalId>,
    /// The constants set directly to a function, at the root or nested in recorded code.
    function_constants: BTreeSet<LocalId>,
}

impl InitUses {
    pub(super) fn record(&mut self, site: UseSite, used: Use) {
        self.by_site.entry(site).or_default().push(used);
    }

    /// Notes a function declared inside recorded code, so the calls of it are recorded.
    pub(super) fn add_nested_function(&mut self, local: LocalId) {
        self.nested_functions.insert(local);
    }

    /// Notes a constant set directly to a function, so the calls of it are recorded.
    pub(super) fn add_function_constant(&mut self, local: LocalId) {
        self.function_constants.insert(local);
    }

    pub(super) fn of(&self, site: UseSite) -> &[Use] {
        self.by_site.get(&site).map_or(&[], Vec::as_slice)
    }

    /// Every function that is a use site, with what it uses.
    pub(super) fn functions(&self) -> impl Iterator<Item = (LocalId, &[Use])> {
        self.by_site.iter().filter_map(|(site, uses)| match site {
            UseSite::Function(function) => Some((*function, uses.as_slice())),
            UseSite::Initializer(_) => None,
        })
    }
}

/// One function an initializer's calls reach: the use that calls it, and the step whose
/// function makes that call (`None` for a function the initializer calls itself).
struct Step {
    function: LocalId,
    via: Use,
    parent: Option<usize>,
}

impl ResolveCtx<'_> {
    /// The root position of `local`, when it's a value declared at the root of the body.
    pub(super) fn root_value(&self, local: LocalId) -> Option<usize> {
        let decl = self.root.by_local.get(&local)?;
        (decl.kind == DeclKind::Value).then_some(decl.index)
    }

    /// Whether a call of `local` runs code of the body that is recorded: it's a function of its
    /// root, one nested in recorded code, or a constant set directly to one.
    fn is_function(&self, local: LocalId) -> bool {
        let at_root = self.root.by_local.get(&local);
        at_root.is_some_and(|decl| decl.kind == DeclKind::Function)
            || self.uses.nested_functions.contains(&local)
            || self.uses.function_constants.contains(&local)
    }

    /// Records a use of one of the body's root declarations, or of a function nested in
    /// recorded code, for the initializer-order check, when the code being resolved runs with
    /// an initializer or a function. A value is read where it's named; a function runs only
    /// where it's called or handed straight to a call.
    pub(super) fn record_use(&mut self, local: LocalId, at: ExprId, path_use: PathUse) {
        let Some(site) = self.enclosing.record else {
            return;
        };
        let is_function = self.is_function(local);
        if let PathUse::FirstValueOf(constant) = path_use
            && is_function
        {
            let run = Use {
                local,
                at,
                runs: true,
                may_be_a_field: false,
            };
            self.uses.add_function_constant(constant);
            self.uses.record(UseSite::Function(constant), run);
        }
        let runs = is_function && path_use == PathUse::Run;
        if runs || self.root_value(local).is_some() {
            let used = Use {
                local,
                at,
                runs,
                may_be_a_field: path_use == PathUse::KeyOrField,
            };
            self.uses.record(site, used);
        }
    }

    /// Resolves `init`, all of the first value of `constant`. A lambda there runs where the
    /// constant is called, so what it uses is recorded as the constant's.
    pub(super) fn resolve_first_value_of_constant(&mut self, constant: LocalId, init: ExprId) {
        let is_recorded = self.enclosing.record.is_some();
        if let Expr::Lambda(lambda) = self.body.exprs[init]
            && is_recorded
        {
            self.uses.add_function_constant(constant);
            let its_own = Enclosing {
                record: Some(UseSite::Function(constant)),
                ..self.enclosing.runs_later()
            };
            self.resolve_lambda(lambda, its_own);
        } else if let Expr::Path(_) = self.body.exprs[init] {
            self.resolve_path(init, Next::Other, PathUse::FirstValueOf(constant));
        } else {
            self.resolve_expr(init);
        }
    }

    /// Reports `F010` once for each value an initializer reaches through function calls while
    /// it's declared below that initializer, and `F013` when it reaches the value the
    /// initializer sets, naming the shortest call chain.
    pub(super) fn check_initializer_order(&mut self) {
        let body = self.body;
        let initializers: Vec<(LocalId, usize)> = body.blocks[body.root]
            .stmts
            .iter()
            .enumerate()
            .filter_map(|(index, &stmt_id)| {
                if let Stmt::Value {
                    local,
                    init: Some(_),
                    ..
                } = &body.stmts[stmt_id]
                {
                    Some((*local, index))
                } else {
                    None
                }
            })
            .collect();
        if initializers.is_empty() {
            return;
        }
        let graph = CallGraph::build(self);
        for (declared, index) in initializers {
            self.check_one_initializer(&graph, declared, index);
        }
    }

    /// Breadth-first over the calls the initializer of `declared` makes, so the first chain
    /// that reaches a value is a shortest one, ties going to the earlier use in written order.
    /// A function whose reads all stay above the initializer can't lead to an error, so the
    /// walk never enters it: that leaves every chain it finds as it was. A read that may be a
    /// field's name is an error only if it turns out to be one, and only where no other read of
    /// that value is.
    fn check_one_initializer(&mut self, graph: &CallGraph, declared: LocalId, init_index: usize) {
        let reaches_below = |function: LocalId| graph.furthest_read(function) >= Some(init_index);
        let mut steps: Vec<Step> = Vec::new();
        let mut visited: BTreeSet<LocalId> = BTreeSet::new();
        for &used in self.uses.of(UseSite::Initializer(declared)) {
            if used.runs && reaches_below(used.local) && visited.insert(used.local) {
                steps.push(Step {
                    function: used.local,
                    via: used,
                    parent: None,
                });
            }
        }

        let mut reported: BTreeSet<LocalId> = BTreeSet::new();
        let mut found = Vec::new();
        let mut waiting = Vec::new();
        let mut next = 0;
        while let Some(step) = steps.get(next) {
            let function = step.function;
            for &used in self.uses.of(UseSite::Function(function)) {
                if self.root_value(used.local) >= Some(init_index) {
                    if used.may_be_a_field {
                        let error = self.initializer_read(declared, &steps, next, used);
                        waiting.push((used, error));
                    } else if reported.insert(used.local) {
                        found.push(self.initializer_read(declared, &steps, next, used));
                    }
                }
                if used.runs && reaches_below(used.local) && visited.insert(used.local) {
                    steps.push(Step {
                        function: used.local,
                        via: used,
                        parent: Some(next),
                    });
                }
            }
            next += 1;
        }
        self.out.diagnostics.extend(found);
        let waiting = waiting
            .into_iter()
            .filter(|(read, _)| !reported.contains(&read.local))
            .map(|(read, error)| (read.at, error));
        self.out.key_errors.extend(waiting);
    }

    /// The error for the initializer of `declared` reaching `read` through the calls that lead
    /// to `steps[last]`: at its first call, naming every function on the way, in the order the
    /// initializer calls them ("`total` is set by calling sum, which calls rate, which reads
    /// `taxRate`, declared below": Components and bodies → The body, rule 4).
    fn initializer_read(
        &self,
        declared: LocalId,
        steps: &[Step],
        last: usize,
        read: Use,
    ) -> Diagnostic {
        let name_of = |local: LocalId| Arg::Name(self.body.locals[local].name.clone());
        let mut path = vec![last];
        while let Some(parent) = steps[*path.last().expect("not empty")].parent {
            path.push(parent);
        }
        path.reverse();

        let calls = Arg::Note(
            NoteId::CallPath,
            path.iter()
                .map(|&step| name_of(steps[step].function))
                .collect(),
        );
        let at = self.anchor(ResolveAnchor::Expr(steps[path[0]].via.at));
        if read.local == declared {
            // The value the initializer sets, read before it exists.
            Diagnostic::new(
                F013 {
                    name: name_of(declared),
                    function: calls,
                },
                at,
            )
        } else {
            Diagnostic::new(
                F010 {
                    name: name_of(declared),
                    function: calls,
                    later: name_of(read.local),
                },
                at,
            )
        }
    }
}
