//! The functions that are handed to an event or to a function of the library. A lambda's code runs in the context that this
//! fixes, or in that of the call if it fixes none, as `map` does. So does a call of a function that's handed over by its
//! name (Language specification → Effects and contexts → Functions as values, rule 1).

use laros_base::ItemKey;
use laros_hir::{
    BlockId, Body, CallArg, Expr, ExprId, KeptAs, LibraryFile, LibraryFunction, Resolution,
};
use laros_types::{ItemSignatureKind, Ty, is_question};

use super::super::model::{BodyPlace, Callee, LinkEnd, LinkKind, OnFailure, Origin, Region};
use super::reads::Read;
use super::{Cause, Walk};
use crate::contexts::Context;

/// How a function of the library calls one that it's given.
#[derive(Debug, Clone, Copy)]
pub(super) struct Taken {
    /// The context that it fixes. If it fixes none, it's that of the call.
    pub(super) context: Option<Context>,
    /// Whether that's a part of the call, as for the test of `filter`. What `onDone:` gets is kept for later.
    at_once: bool,
}

/// When something calls the functions that it's given.
#[derive(Debug, Clone, Copy)]
pub(super) enum When {
    /// In a context that it fixes.
    In(Context),
    /// Right away, as a part of the code in this region of the body.
    Here(u32),
}

impl Walk<'_> {
    /// Walks a `value` that's handed to something that calls each function in it. Those that are handed over by their names
    /// are called from the body `place`. Gives each body that holds what runs then.
    pub(super) fn read_handed(
        &mut self,
        value: ExprId,
        place: BodyPlace,
        when: When,
        reads: &mut Vec<Read>,
    ) -> Vec<BodyPlace> {
        let of = self.of;
        let mut named = Vec::new();
        let mut runs = Vec::new();
        for function in of.body.values_of(value) {
            if let Expr::Lambda(lambda) = of.body.exprs[function] {
                self.place(BodyPlace::Function(lambda), when);
                if matches!(when, When::In(Context::Task)) {
                    self.shown_by_an_action(of.body.inner[lambda].block);
                }
                runs.push(BodyPlace::Function(lambda));
                continue;
            }
            let ty = of.types.expr_ty.get(function);
            let is_function = ty.is_some_and(|ty| matches!(ty.behind_null(), Ty::Fn(_)));
            if is_function && is_name(of.body, function) {
                named.push(function);
            }
            // A function of the block that's named as a task is one, wherever it's declared.
            if let When::In(Context::Task) = when
                && let Some(&Resolution::Local(local)) = of.names.expr_resolutions.get(function)
                && let Some(&function) = self.functions.get(local)
            {
                self.place(BodyPlace::Function(function), when);
            }
        }
        self.read(value, reads);
        if !named.is_empty() {
            let region = self.place(place, when);
            self.body_at(place, Some(region), None, None, |this| {
                for function in named {
                    let cause = this.enter(Origin::Expr(function));
                    this.call(function, function, &[], cause, &mut Vec::new());
                }
            });
            runs.push(place);
        }
        runs
    }

    /// Notes where the body `place` runs, and gives the region as far as it's known now.
    fn place(&mut self, place: BodyPlace, when: When) -> Region {
        match when {
            When::In(context) => {
                if let BodyPlace::Function(function) = place {
                    self.fixed.insert(function, context);
                }
                Region::Fixed(context)
            }
            When::Here(region) => {
                self.run_at_once.insert(place, (self.here, region));
                self.bodies[self.here].graph.regions[region as usize]
            }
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

    /// Walks the arguments `args` of the node `call`, whose functions are `taken` so, and gives what each one is made from.
    /// Those that `isnt_read` says yes to are made from nothing.
    pub(super) fn read_args(
        &mut self,
        (call, cause): (u32, Cause),
        args: &[CallArg],
        taken: &[Option<Taken>],
        isnt_read: impl Fn(ExprId) -> bool,
    ) -> Vec<Vec<Read>> {
        let region = self.bodies[self.here].graph.nodes[call as usize].region;
        let read = args.iter().zip(taken).map(|(arg, taken)| {
            let mut reads = Vec::new();
            match taken {
                _ if isnt_read(arg.value) => {}
                Some(taken) => {
                    let when = taken.context.map_or(When::Here(region), When::In);
                    let place = BodyPlace::Handed(arg.value);
                    let runs = self.read_handed(arg.value, place, when, &mut reads);
                    for body in runs.into_iter().filter(|_| taken.at_once) {
                        let body = LinkEnd::Body(self.id(body));
                        self.link(LinkKind::Calls, call, body, cause);
                    }
                    // Code that runs later adds nothing to who hands it over but what picks it.
                    if matches!(taken.context, Some(Context::Handler | Context::Task)) {
                        reads.retain(|read| read.is_condition);
                    }
                }
                None => self.read(arg.value, &mut reads),
            }
            reads
        });
        read.collect()
    }

    /// How `called` calls the functions in each of the arguments `args`, if it's a function of the library and the argument
    /// is for one. `on_a_value` says that its first parameter is the value before the dot.
    pub(super) fn taken_by(
        &self,
        called: &Callee,
        on_a_value: bool,
        args: &[CallArg],
    ) -> Vec<Option<Taken>> {
        let Callee::Api(called) = called else {
            return vec![None; args.len()];
        };
        let Some(function) = declared(called) else {
            let runs = Taken {
                context: None,
                at_once: true,
            };
            return vec![Some(runs); args.len()];
        };
        let on_a_value = function.on_a_value && on_a_value;
        let signature = self.db.signature(called);
        let ItemSignatureKind::Function(signature) = &signature.kind else {
            return vec![None; args.len()];
        };
        let mut by_place = signature.params.iter().skip(usize::from(on_a_value));
        let taken = args.iter().map(|arg| {
            let param = match &arg.name {
                Some(name) => signature.params.iter().find(|param| param.name == *name),
                None => by_place.next(),
            }?;
            let kept = KeptAs::of(called, &param.name);
            let context = match kept {
                Some(KeptAs::Task) => Some(Context::Task),
                Some(KeptAs::Handler) => Some(Context::Handler),
                Some(KeptAs::Question) => Some(Context::Pure),
                None => is_question(signature, param).then_some(Context::Pure),
            };
            // What `action` keeps is a `Task`, which stands for more than one type of function.
            let is_function = matches!(param.ty.behind_null(), Ty::Fn(_));
            (kept.is_some() || is_function).then_some(Taken {
                context,
                at_once: kept.is_none(),
            })
        });
        taken.collect()
    }
}

/// What the library's files say of the function `called`. `None` for `Async.all` and `Async.settled`, which no file can
/// declare. They run what they're given right away, and a `?` in there leaves the function that calls them.
fn declared(called: &ItemKey) -> Option<&'static LibraryFunction> {
    let mut functions = LibraryFile::at(&called.file)?.functions().iter();
    functions.find(|it| it.key == *called)
}

/// Whether `value` only names something, like `props.onPick`. A function that a call gives was kept, so it's `pure`
/// whoever calls it.
pub(super) fn is_name(body: &Body, mut value: ExprId) -> bool {
    while let Expr::Field { base, .. } = body.exprs[value] {
        value = base;
    }
    matches!(body.exprs[value], Expr::Path(_))
}
