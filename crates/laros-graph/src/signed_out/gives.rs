//! Whether a function gives personal data while nobody is signed in.

use std::collections::HashSet;
use std::sync::Arc;

use laros_base::{ItemKey, Name};
use laros_hir::{CallArg, Expr, ExprId, Resolution};
use laros_types::{DeclDb, Ty, TypeDeclKind, label_in};

use crate::body_graph::{Callee, ItemGraph, NodeKind, Origin, TypedBody};

use super::runs::{GuestRun, Visitor, guest_run};

/// A declaration while nobody is signed in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SignedOut {
    /// Whether it takes a value that's `null` then. If not, it does the same for everyone.
    pub fixes: bool,
    /// The first value that it may give then and that holds personal data.
    pub gives_pii: Option<GivenPii>,
}

/// A value that's given and holds personal data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GivenPii {
    pub at: ExprId,
    pub pii: Pii,
}

/// Personal data in a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pii {
    /// The fields that lead to it, like `author.email`. None lead to one that's the value itself, or an item of it.
    pub path: Vec<Name>,
    /// Its type, like `Pii<string>`.
    pub ty: Ty,
}

/// Works out what `item` gives while nobody is signed in. `view_of` answers that for a function that it calls.
#[must_use]
pub fn signed_out(
    db: &dyn DeclDb,
    item: &ItemKey,
    of: TypedBody<'_>,
    graph: &ItemGraph,
    view_of: &dyn Fn(&ItemKey) -> Arc<SignedOut>,
) -> SignedOut {
    let run = guest_run(db, item, of);
    let mut search = Search {
        db,
        of,
        graph,
        run: &run,
        view_of,
        searched: HashSet::new(),
    };
    let gives_pii = run.given.iter().find_map(|&at| {
        let pii = search.one(at)?;
        Some(GivenPii { at, pii })
    });
    SignedOut {
        fixes: run.fixes,
        gives_pii,
    }
}

struct Search<'a> {
    db: &'a dyn DeclDb,
    of: TypedBody<'a>,
    graph: &'a ItemGraph,
    run: &'a GuestRun,
    view_of: &'a dyn Fn(&ItemKey) -> Arc<SignedOut>,
    /// The values that were looked through and hold none. A constant may be named many times, or by itself.
    searched: HashSet<ExprId>,
}

impl<'a> Search<'a> {
    /// The first personal data in what `value` may turn out to be.
    fn any(&mut self, value: ExprId) -> Option<Pii> {
        let values = self.run.values_of(self.of, value);
        laros_base::maybe_grow(|| values.into_iter().find_map(|value| self.one(value)))
    }

    /// The first personal data in `value`. What's put together in the block holds what its parts hold: a `[]` holds
    /// nothing, whatever the list is of. Any other value may hold what its type says, and so may a constant that's
    /// declared as a `Pii`.
    fn one(&mut self, value: ExprId) -> Option<Pii> {
        if !self.searched.insert(value) {
            return None;
        }
        let of = self.of;
        let written = &of.body.exprs[value];
        let ty = of.types.expr_ty.get(value);
        if let &(Expr::ChainEnd(inner) | Expr::Try(inner)) = written {
            return self.any(inner);
        }
        let is_labeled = ty.is_some_and(|ty| matches!(ty.behind_null(), Ty::Pii(_)));
        if !is_labeled
            && let Some(&Resolution::Local(local)) = of.names.expr_resolutions.get(value)
            && let Some(set_to) = self.run.set_to(local)
        {
            return self.any(set_to);
        }
        if let Expr::List(items) = written {
            return items.iter().find_map(|&item| self.any(item));
        }
        if let Expr::Map(entries) = written {
            return entries.iter().find_map(|&(_, entry)| self.any(entry));
        }
        if let Expr::Record { fields, .. } = written {
            let mut fields = fields.iter();
            return fields.find_map(|(name, value)| self.field(ty?, name, *value));
        }
        if let Expr::Call { callee, args, .. } = written {
            let called = self.called(value);
            // `Response(200, body: list)` is a call in the graph, and only builds one too.
            let name = of.names.expr_resolutions.get(*callee);
            let is_a_type = matches!(name, Some(Resolution::Std(it)) if it.is_type());
            if called.is_none() || is_a_type {
                // `user.with(name: "Ann")` holds what `user` does, too.
                let base = if let Expr::Field { base, .. } = of.body.exprs[*callee] {
                    self.any(base)
                } else {
                    None
                };
                return base.or_else(|| args.iter().find_map(|arg| self.any(arg.value)));
            }
            if let Some(Callee::Item(item)) = called
                && self.passes_no_visitor(item, args)
            {
                return (self.view_of)(item).gives_pii.clone().map(|it| it.pii);
            }
        }
        let (path, ty) = label_in(self.db, ty?)?;
        Some(Pii { path, ty })
    }

    /// The first personal data in the field `name` of a new `record`, which is set to `value`. In one that's declared as
    /// a `Pii`, everything is.
    fn field(&mut self, record: &Ty, name: &Name, value: ExprId) -> Option<Pii> {
        let declared = if let Ty::Adt(record) = record
            && let declared = self.db.type_decl(record.def.key()?)?
            && let TypeDeclKind::Record { fields, .. } = &declared.kind
        {
            let field = fields.iter().find(|field| field.name == *name)?;
            Some(field.ty.behind_null().clone())
        } else {
            None
        };
        let is_empty = self.run.values_of(self.of, value).is_empty();
        let mut found = match declared {
            Some(ty @ Ty::Pii(_)) if !is_empty => Pii {
                path: Vec::new(),
                ty,
            },
            _ => self.any(value)?,
        };
        found.path.insert(0, name.clone());
        Some(found)
    }

    /// What the call `call` calls. `None` if it only builds a value, like `Ok(user)`.
    fn called(&self, call: ExprId) -> Option<&'a Callee> {
        let mut nodes = self.graph.bodies.iter().flat_map(|body| &body.nodes);
        let node = nodes.find(|node| node.origin == Origin::Expr(call))?;
        if let NodeKind::Call(callee) = &node.kind {
            Some(callee)
        } else {
            None
        }
    }

    /// Whether `item` takes who's signed in, and a call with the arguments `args` says that nobody is.
    fn passes_no_visitor(&self, item: &ItemKey, args: &[CallArg]) -> bool {
        let visitor = Visitor::of(self.db, item);
        let is_null = |(at, name): &(usize, Name)| {
            let mut by_name = args.iter().filter(|arg| arg.name.as_ref() == Some(name));
            let by_place = args.get(*at).filter(|arg| arg.name.is_none());
            let arg = by_place.or_else(|| by_name.next());
            arg.is_some_and(|arg| self.run.values_of(self.of, arg.value).is_empty())
        };
        !visitor.is_none() && visitor.params.iter().all(is_null)
    }
}
