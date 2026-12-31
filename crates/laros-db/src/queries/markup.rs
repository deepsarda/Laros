//! The queries of the parse-back check (Compiler → 20. The parse-back check): does a browser's HTML parser
//! build the markup that each declaration writes? Backed by the Salsa-free core in `laros-parse-back`.
//!
//! They run beside type checking, and read of it what each `@{ }` inserts. None reads a route:
//! [`layout_fit`](super::graph::routes::layout_fit), which looks at a page in its layouts, stands with the routes.

use std::sync::Arc;

use laros_base::{ArenaMap, ItemKey, Name};
use laros_diagnostics::{BodyPart, BodyRef, Diagnostic};
use laros_hir::{Body, BodyResolution, ExprId};
use laros_parse_back::{Bodies, Inserted, MarkupShape, Misfit, ShapeOrigins, Unfit, WrittenMarkup};
use laros_types::{BodyTypes, Ty, is_std_named};

use crate::Db;
use crate::inputs::{ItemId, NameId};

use super::hir::{body, body_resolution, signature_body, signature_resolution};
use super::types::infer;

/// How often the answers of components that show each other are asked for again. A few times are enough for
/// any real ones, and salsa stops the compiler after 200.
const MAX_ROUNDS: u32 = 100;

/// What there is of the markup in a declaration's block, and in its signature, where a prop's default can be one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfBodies<T> {
    pub block: T,
    pub signature: T,
}

impl<T> OfBodies<T> {
    pub const fn of(&self, part: BodyPart) -> &T {
        match part {
            BodyPart::Block => &self.block,
            BodyPart::Signature => &self.signature,
        }
    }

    fn map<U>(&self, change: impl Fn(&T) -> U) -> OfBodies<U> {
        OfBodies {
            block: change(&self.block),
            signature: change(&self.signature),
        }
    }
}

/// What the check asks of other bodies, from the queries.
pub(super) struct DbBodies<'db> {
    pub(super) db: &'db dyn Db,
}

impl DbBodies<'_> {
    fn item(&self, key: &ItemKey) -> ItemId<'_> {
        ItemId::new(self.db, key.clone())
    }
}

impl Bodies for DbBodies<'_> {
    fn shape(&self, item: &ItemKey) -> Option<Arc<MarkupShape>> {
        Some(markup_shape(self.db, self.item(item)).block)
    }

    fn misfits(&self, item: &ItemKey) -> Arc<[Misfit]> {
        misfits(self.db, self.item(item)).block
    }

    fn unfit_in(&self, item: &ItemKey, element: &Name) -> Arc<[Unfit]> {
        let element = NameId::new(self.db, element.clone());
        unfit_in(self.db, self.item(item), element)
    }
}

/// The markup of a declaration, and what each node of it was written as.
#[salsa::tracked(returns(clone))]
pub fn written_markup<'db>(
    db: &'db dyn Db,
    item: ItemId<'db>,
) -> Arc<OfBodies<(Arc<MarkupShape>, ShapeOrigins)>> {
    let written = |part, body: &Body, names: &BodyResolution| {
        let inserted = if body.exprs.is_empty() {
            ArenaMap::new()
        } else {
            what_values_insert(body, infer(db, item).of(part))
        };
        let (shape, origins) = laros_parse_back::markup_shape(body, names, &inserted);
        (Arc::new(shape), origins)
    };
    Arc::new(OfBodies {
        block: written(BodyPart::Block, &body(db, item), &body_resolution(db, item)),
        signature: written(
            BodyPart::Signature,
            &signature_body(db, item),
            &signature_resolution(db, item),
        ),
    })
}

/// The markup of a declaration, as a browser's parser sees it.
///
/// Firewall: a reworded text, another class, an edited handler and a comment leave it equal, and nothing of the
/// check runs again.
#[salsa::tracked(returns(clone))]
pub fn markup_shape<'db>(db: &'db dyn Db, item: ItemId<'db>) -> OfBodies<Arc<MarkupShape>> {
    written_markup(db, item).map(|(shape, _)| shape.clone())
}

/// What doesn't fit inside the markup of a declaration.
#[salsa::tracked(returns(clone))]
fn misfits<'db>(db: &'db dyn Db, item: ItemId<'db>) -> OfBodies<Arc<[Misfit]>> {
    markup_shape(db, item).map(|shape| laros_parse_back::misfits(shape).into())
}

/// The errors about markup that a browser builds another way, inside the markup of one declaration.
#[salsa::tracked(returns(clone))]
pub fn parse_back<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<[Diagnostic]> {
    let misfits = misfits(db, item);
    let errors = [BodyPart::Block, BodyPart::Signature].map(|part| {
        errors_in(db, item, part, misfits.of(part), |markup, misfit| {
            markup.error_inside(misfit)
        })
    });
    errors.concat().into()
}

/// What of a declaration's markup, and of all that it shows, can't stand inside `element`.
///
/// Firewall: for nearly every element that's nothing, before an edit and after it.
#[salsa::tracked(returns(clone), cycle_fn = unfit_in_cycle_fn, cycle_initial = unfit_in_initial)]
pub fn unfit_in<'db>(db: &'db dyn Db, item: ItemId<'db>, element: NameId<'db>) -> Arc<[Unfit]> {
    laros_parse_back::unfit_in(item.key(db), element.name(db), &DbBodies { db }).into()
}

fn unfit_in_initial<'db>(
    _db: &'db dyn Db,
    _id: salsa::Id,
    _last_provisional: Option<&Arc<[Unfit]>>,
    _item: ItemId<'db>,
    _element: NameId<'db>,
) -> Arc<[Unfit]> {
    Arc::from([])
}

fn unfit_in_cycle_fn<'db>(
    _db: &'db dyn Db,
    cycle: &salsa::Cycle,
    last_provisional: &Arc<[Unfit]>,
    value: Arc<[Unfit]>,
    _item: ItemId<'db>,
    _element: NameId<'db>,
) -> Arc<[Unfit]> {
    if cycle.iteration() < MAX_ROUNDS {
        value
    } else {
        last_provisional.clone()
    }
}

/// The errors about markup that doesn't fit where a declaration uses it: a component in the elements around its
/// tag, and what's between its tags where the component shows that.
#[salsa::tracked(returns(clone))]
pub fn fit_checks<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<[Diagnostic]> {
    let misfits = laros_parse_back::fit_checks(item.key(db), &DbBodies { db });
    errors_in(db, item, BodyPart::Block, &misfits, |markup, misfit| {
        markup.error_between(misfit)
    })
    .into()
}

/// The error for each of `misfits`. What the markup was written as is only read if there's one, so an edit that
/// moves it doesn't run the check of correct markup again.
pub(super) fn errors_in<T>(
    db: &dyn Db,
    item: ItemId<'_>,
    part: BodyPart,
    misfits: &[T],
    error: impl Fn(&WrittenMarkup<'_>, &T) -> Diagnostic,
) -> Vec<Diagnostic> {
    if misfits.is_empty() {
        return Vec::new();
    }
    let written = written_markup(db, item);
    let (shape, origins) = written.of(part);
    let body = match part {
        BodyPart::Block => body(db, item),
        BodyPart::Signature => signature_body(db, item),
    };
    let markup = WrittenMarkup {
        at: &BodyRef {
            item: item.key(db).clone(),
            part,
        },
        body: &body,
        shape,
        origins,
    };
    misfits.iter().map(|it| error(&markup, it)).collect()
}

/// What each expression of `body` inserts where it stands in markup, by its type.
fn what_values_insert(body: &Body, inferred: &BodyTypes) -> ArenaMap<ExprId, Inserted> {
    let types = body
        .exprs
        .iter()
        .filter_map(|(id, _)| Some((id, inferred.expr_ty.get(id)?)));
    types
        .filter_map(|(id, ty)| Some((id, what_it_inserts(ty)?)))
        .collect()
}

/// A function counts as what it gives. What's unknown, or shows nothing, has no answer.
fn what_it_inserts(ty: &Ty) -> Option<Inserted> {
    let mut ty = ty;
    loop {
        ty = if let Ty::Nullable(inner) = ty {
            inner
        } else if let Ty::Fn(function) = ty {
            &function.ret
        } else {
            break;
        };
    }
    if matches!(ty, Ty::Unknown | Ty::Void | Ty::Never) {
        None
    } else if is_std_named(ty, "Markup") {
        Some(Inserted::Markup)
    } else if is_std_named(ty, "SafeHtml") {
        Some(Inserted::SafeHtml)
    } else {
        Some(Inserted::Text)
    }
}
