//! Who calls whom in the app.

use std::sync::Arc;

use laros_base::ItemKey;
use laros_diagnostics::BodyPart;
use laros_graph::body_graph::TypedBody;
use laros_graph::calls::{self, Step};

use crate::Db;
use crate::inputs::ItemId;
use crate::queries::hir::{body, body_resolution, signature_body, signature_resolution};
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
