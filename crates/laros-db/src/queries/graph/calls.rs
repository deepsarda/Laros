//! Who calls whom in the app, and which declarations have to be worked out together.

use std::collections::BTreeMap;
use std::sync::Arc;

use laros_base::{ItemKey, ItemKind};
use laros_diagnostics::{BodyPart, Diagnostic};
use laros_graph::body_graph::TypedBody;
use laros_graph::calls::{self, CallGroup, CallGroups, Step, solve_ring};

use crate::Db;
use crate::inputs::ItemId;
use crate::laros_file as laros;
use crate::queries::hir::{
    body, body_resolution, laros_file_at, signature_body, signature_resolution,
};
use crate::queries::types::{DbDecl, infer, signature};

/// The declarations of the app whose code runs, or may run, when that of `item` does ([`calls::steps`]).
///
/// Firewall: it comes out equal after an edit that calls nothing new and leaves no call out.
#[salsa::tracked(returns(clone))]
pub fn callees<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<[ItemKey]> {
    calls::callees(steps(db, item))
}

fn steps<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Vec<Step> {
    let types = infer(db, item);
    let (block, names) = (body(db, item), body_resolution(db, item));
    let block = TypedBody {
        body: &block,
        names: &names,
        types: &types.block,
    };
    let block = (BodyPart::Block, block);
    let decls = DbDecl { db };
    if !signature(db, item).has_code {
        return calls::steps(&decls, &[block]);
    }
    let (body, names) = (signature_body(db, item), signature_resolution(db, item));
    let of_signature = TypedBody {
        body: &body,
        names: &names,
        types: &types.signature,
    };
    calls::steps(&decls, &[(BodyPart::Signature, of_signature), block])
}

/// The rings of the calls in the app.
///
/// Firewall: a call that comes or goes runs it again, and it comes out equal unless a ring opens or closes.
#[salsa::tracked(returns(clone))]
pub fn call_groups(db: &dyn Db) -> Arc<CallGroups> {
    let items = laros::laros_files(db).flat_map(|file| {
        let tree = laros::file_items(db, file);
        let keys: Vec<ItemKey> = tree.all_items().map(|item| item.key.clone()).collect();
        keys
    });
    let calls = items.map(|key| {
        let calls = callees(db, ItemId::new(db, key.clone()));
        (key, calls)
    });
    let go_on = || db.unwind_if_revision_cancelled();
    Arc::new(CallGroups::new(&calls.collect(), go_on))
}

/// How many declarations [`group_of`] looks at by itself. Nearly every declaration gets to fewer. Without a limit, a long
/// chain of calls would be walked once for each of its functions.
pub const MOST_LOOKED_AT: usize = 100;

/// The ring of calls that `item` is in. `None` for one whose facts need no rounds.
///
/// Firewall: it follows the calls from `item`, so it reads nothing of a declaration that `item` never gets to. Only where
/// that's more than [`MOST_LOOKED_AT`], it asks for the rings of the whole app. It comes out equal for every declaration
/// whose ring stays as it was.
#[salsa::tracked(returns(clone))]
pub fn group_of<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Option<CallGroup> {
    let mut calls = BTreeMap::new();
    let mut open = vec![item.key(db).clone()];
    while let Some(next) = open.pop() {
        if calls.contains_key(&next) {
            continue;
        }
        if calls.len() == MOST_LOOKED_AT {
            return call_groups(db).group_of(item.key(db));
        }
        let called = callees(db, ItemId::new(db, next.clone()));
        open.extend(called.iter().cloned());
        calls.insert(next, called);
    }
    CallGroups::new(&calls, || {}).group_of(item.key(db))
}

/// The answer about `item` among those about its ring, which `of_ring` gives for the first in the ring. `None` for one
/// that's in none.
pub(super) fn from_ring<'db, T: Clone>(
    db: &'db dyn Db,
    item: ItemId<'db>,
    of_ring: fn(&'db dyn Db, ItemId<'db>) -> Arc<[T]>,
) -> Option<T> {
    let CallGroup(ring) = group_of(db, item)?;
    let at = ring.binary_search(item.key(db)).ok()?;
    let first = ItemId::new(db, ring[0].clone());
    Some(of_ring(db, first)[at].clone())
}

/// What gives the answer about a declaration that's called.
type AnswerOf<'a, T> = dyn Fn(&ItemKey) -> T + 'a;

/// The answers about all in the ring of `first`, in its order. `one` works out that about a declaration with those about
/// what it calls. For what's outside the ring, `ask` gives them.
///
/// This stands in for salsa's own cycles. With those, a ring of 200 may need more rounds than salsa allows, and where two
/// answers could stand, whoever asks first decides.
pub(super) fn of_ring<'db, T: Clone + Default + PartialEq>(
    db: &'db dyn Db,
    first: ItemId<'db>,
    ask: fn(&'db dyn Db, ItemId<'db>) -> T,
    one: fn(&'db dyn Db, ItemId<'db>, &AnswerOf<'_, T>) -> T,
) -> Arc<[T]> {
    let id = |item: &ItemKey| ItemId::new(db, item.clone());
    let answer = |item: &ItemKey, known: &dyn Fn(&ItemKey) -> Option<T>| {
        let of = |called: &ItemKey| known(called).unwrap_or_else(|| ask(db, id(called)));
        one(db, id(item), &of)
    };
    let ring = group_of(db, first).unwrap_or_default();
    solve_ring(&ring, |item| callees(db, id(item)), answer).into()
}

/// The errors of the constants at the top of a file whose value needs itself, one for each ring of calls that has such
/// a constant.
#[salsa::tracked(returns(clone))]
pub(crate) fn constant_cycles(db: &dyn Db) -> Arc<[Diagnostic]> {
    let groups = call_groups(db);
    let errors = groups.rings().filter_map(|ring| {
        let mut constants: Vec<ItemKey> = ring.to_vec();
        constants.retain(|item| item.kind == ItemKind::Constant);
        constants.sort_by_cached_key(|item| (item.file.clone(), written_at(db, item)));
        calls::needs_itself(&constants, |item| steps(db, ItemId::new(db, item.clone())))
    });
    errors.collect()
}

/// The place of `item` among the declarations of its file.
fn written_at(db: &dyn Db, item: &ItemKey) -> Option<usize> {
    let tree = laros::file_items(db, laros_file_at(db, &item.file)?);
    tree.items.iter().position(|it| it.key == *item)
}
