//! The functions that are handed to an event, or to a function of the library that fixes their context. A lambda's code
//! runs in it, and so does a call of a function that's handed over by its name (Language specification → Effects and
//! contexts → Functions as values, rule 1).

use laros_base::ItemKey;
use laros_hir::{BlockId, Body, CallArg, Expr, ExprId, KeptAs, LibraryFile, Resolution};
use laros_types::{ItemSignatureKind, Ty, is_question};

use super::super::model::{BodyPlace, Callee, OnFailure, Origin};
use super::Walk;
use super::reads::Read;
use crate::contexts::Context;

impl Walk<'_> {
    /// Walks a `value` that's handed to something that calls each function in it in the context `context`. Those that are
    /// handed over by their names are called from there, in the body `place`.
    pub(super) fn read_handed(
        &mut self,
        value: ExprId,
        place: BodyPlace,
        context: Context,
        reads: &mut Vec<Read>,
    ) {
        let of = self.of;
        let mut named = Vec::new();
        for function in of.body.values_of(value) {
            let id = if let Expr::Lambda(lambda) = of.body.exprs[function] {
                Some(lambda)
            } else {
                let ty = of.types.expr_ty.get(function);
                let is_function = ty.is_some_and(|ty| matches!(ty.behind_null(), Ty::Fn(_)));
                if is_function && is_name(of.body, function) {
                    named.push(function);
                }
                // A function of the block that's named as a task is one, wherever it's declared.
                match of.names.expr_resolutions.get(function) {
                    Some(&Resolution::Local(local)) if context == Context::Task => {
                        self.functions.get(local).copied()
                    }
                    _ => None,
                }
            };
            self.fixed.extend(id.map(|id| (id, context)));
            if let Expr::Lambda(lambda) = of.body.exprs[function]
                && context == Context::Task
            {
                self.shown_by_an_action(of.body.inner[lambda].block);
            }
        }
        self.read(value, reads);
        if !named.is_empty() {
            self.block_at(place, context, None, |this| {
                for function in named {
                    let cause = this.enter(Origin::Expr(function));
                    this.call(function, function, &[], cause, &mut Vec::new());
                }
            });
        }
    }

    /// Notes that an action shows what the block of its function gives, and a failure of that too: `action(() =>
    /// addTodo(text))` does what `action(addTodo)` does.
    fn shown_by_an_action(&mut self, block: BlockId) {
        for value in self.of.body.values_of_block(block) {
            for link in self.of.body.chain_of(value) {
                if !self.on_failure.contains(link) {
                    self.on_failure.insert(link, OnFailure::Passed);
                }
            }
        }
    }

    /// Walks the arguments `args` of a call that runs their functions in `contexts`, and gives what each one is made from.
    /// Those that `isnt_read` says yes to are made from nothing.
    pub(super) fn read_args(
        &mut self,
        args: &[CallArg],
        contexts: &[Option<Context>],
        isnt_read: impl Fn(ExprId) -> bool,
    ) -> Vec<Vec<Read>> {
        let args = args.iter().zip(contexts.iter().copied());
        let read = args.map(|(arg, context)| {
            let mut reads = Vec::new();
            match context {
                _ if isnt_read(arg.value) => {}
                Some(context) => {
                    let place = BodyPlace::Handed(arg.value);
                    self.read_handed(arg.value, place, context, &mut reads);
                    // Code that runs later adds nothing to who hands it over but what picks it.
                    if matches!(context, Context::Handler | Context::Task) {
                        reads.retain(|read| read.is_condition);
                    }
                }
                None => self.read(arg.value, &mut reads),
            }
            reads
        });
        read.collect()
    }

    /// The context that `called` fixes for the functions in each of the arguments `args`, if the library declares it and it
    /// fixes any. `on_a_value` says that its first parameter is the value before the dot.
    pub(super) fn contexts_fixed(
        &self,
        called: &Callee,
        on_a_value: bool,
        args: &[CallArg],
    ) -> Vec<Option<Context>> {
        let contexts = if let Callee::Api(called) = called {
            self.contexts_of(called, on_a_value, args)
        } else {
            None
        };
        contexts.unwrap_or_else(|| vec![None; args.len()])
    }

    fn contexts_of(
        &self,
        called: &ItemKey,
        on_a_value: bool,
        args: &[CallArg],
    ) -> Option<Vec<Option<Context>>> {
        let mut functions = LibraryFile::at(&called.file)?.functions().iter();
        let on_a_value = functions.find(|it| it.key == *called)?.on_a_value && on_a_value;
        let signature = self.db.signature(called);
        let ItemSignatureKind::Function(signature) = &signature.kind else {
            return None;
        };
        let mut by_place = signature.params.iter().skip(usize::from(on_a_value));
        let contexts = args.iter().map(|arg| {
            let param = match &arg.name {
                Some(name) => signature.params.iter().find(|param| param.name == *name),
                None => by_place.next(),
            }?;
            match KeptAs::of(called, &param.name) {
                Some(KeptAs::Task) => Some(Context::Task),
                Some(KeptAs::Handler) => Some(Context::Handler),
                Some(KeptAs::Question) => Some(Context::Pure),
                None => is_question(signature, param).then_some(Context::Pure),
            }
        });
        Some(contexts.collect())
    }
}

/// Whether `value` only names something, like `props.onPick`. A function that a call gives was kept, so it's `pure`
/// whoever calls it.
pub(super) fn is_name(body: &Body, mut value: ExprId) -> bool {
    while let Expr::Field { base, .. } = body.exprs[value] {
        value = base;
    }
    matches!(body.exprs[value], Expr::Path(_))
}
