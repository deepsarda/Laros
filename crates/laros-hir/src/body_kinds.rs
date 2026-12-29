//! `body_kinds`: how each body of a declaration runs, classified top-down (Compiler → 10. The
//! front end → Queries, and what an edit rebuilds: `body_kinds`).

use std::collections::{BTreeMap, BTreeSet};

use crate::body::visit::{BodyVisitor, walk_body, walk_inner_body};
use crate::body::{Body, InnerBodyId};
use crate::file_kind::FileKind;
use crate::item_tree::ItemKind;
use crate::resolve::{BodyContext, BodyResolution, kept_bodies};
use crate::std_lib::KeptAs;

/// How a body or inner body runs (Compiler → 10. The front end → Bodies).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyKind {
    /// Top-level server/client/worker functions, tasks (`action`/`formFor`), constants, config,
    /// setup, and `impl` methods.
    WaitedCalls,
    /// Components, pages, layouts, stores, event handlers, body functions, effects, timers.
    Lifetime,
    /// Test blocks and test-file helpers.
    Test,
}

/// Computed [`BodyKind`] for a declaration's root body and every nested [`InnerBodyId`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BodyKinds {
    pub root: BodyKind,
    pub inner: BTreeMap<InnerBodyId, BodyKind>,
}

/// Computes [`BodyKinds`] for a declaration's root body and every inner body.
#[must_use]
pub fn compute_body_kinds(
    item_kind: ItemKind,
    file_kind: FileKind,
    body: &Body,
    resolution: &BodyResolution,
) -> BodyKinds {
    let context = BodyContext::new(item_kind, file_kind);
    let root = if context.in_test {
        BodyKind::Test
    } else if context.component_body {
        BodyKind::Lifetime
    } else {
        BodyKind::WaitedCalls
    };

    let kept = kept_bodies(body, resolution);
    let event_handlers = body.event_handler_bodies();
    let mut collector = BodyKindCollector {
        enclosing: root,
        kept: &kept,
        event_handlers: &event_handlers,
        inner: BTreeMap::new(),
    };
    walk_body(&mut collector, body);

    // The traversal is exhaustive and lowering attaches every inner body to a statement or an
    // expression, so each has its kind. A miss is a lowering bug: loud in debug builds, and
    // still a deterministic answer (the root's kind, as for a body written at its root) in
    // release builds.
    debug_assert_eq!(
        collector.inner.len(),
        body.inner.len(),
        "an inner body is unreachable from its body's root"
    );
    for (ib_id, _) in body.inner.iter() {
        collector
            .inner
            .entry(ib_id)
            .or_insert_with(|| inner_kind(ib_id, kept.get(&ib_id).copied(), &event_handlers, root));
    }

    BodyKinds {
        root,
        inner: collector.inner,
    }
}

/// The kind of an inner body written inside a body of kind `enclosing`, `kept` saying how a
/// built-in keeps it, when one does. A task's calls are waited for, and a handler has a lifetime,
/// wherever they're written; any other has the kind of the body around it (Language
/// specification → Expressions → Calls, rule 6).
fn inner_kind(
    ib_id: InnerBodyId,
    kept: Option<KeptAs>,
    event_handlers: &BTreeSet<InnerBodyId>,
    enclosing: BodyKind,
) -> BodyKind {
    match kept {
        Some(KeptAs::Task) => BodyKind::WaitedCalls,
        Some(KeptAs::Handler) => BodyKind::Lifetime,
        Some(KeptAs::Question) | None if event_handlers.contains(&ib_id) => BodyKind::Lifetime,
        Some(KeptAs::Question) | None => enclosing,
    }
}

struct BodyKindCollector<'a> {
    enclosing: BodyKind,
    kept: &'a BTreeMap<InnerBodyId, KeptAs>,
    event_handlers: &'a BTreeSet<InnerBodyId>,
    inner: BTreeMap<InnerBodyId, BodyKind>,
}

impl BodyVisitor for BodyKindCollector<'_> {
    fn visit_inner_body(&mut self, body: &Body, ib_id: InnerBodyId) {
        let kind = inner_kind(
            ib_id,
            self.kept.get(&ib_id).copied(),
            self.event_handlers,
            self.enclosing,
        );
        self.inner.insert(ib_id, kind);
        let outer = std::mem::replace(&mut self.enclosing, kind);
        walk_inner_body(self, body, ib_id);
        self.enclosing = outer;
    }
}
