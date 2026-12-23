//! The calls between a component-like body's functions, and how far below each function's
//! reads go, itself or through the functions it calls: worked out once per body, so the
//! initializer-order check costs one pass over the graph however many initializers there are.

use std::collections::BTreeMap;

use crate::body::LocalId;

use super::ctx::ResolveCtx;
use super::init_order::DeclKind;

/// The functions that are use sites, each with the functions it calls and the furthest
/// root position of a value it reads.
pub(super) struct CallGraph {
    /// Each function's node.
    node_of: BTreeMap<LocalId, usize>,
    /// The nodes each node calls, in written order.
    calls: Vec<Vec<usize>>,
    /// The furthest root position of a value each node reads itself.
    own_read: Vec<Option<usize>>,
    /// The furthest root position of a value each node reads, itself or through calls.
    furthest: Vec<Option<usize>>,
}

impl CallGraph {
    pub(super) fn build(ctx: &ResolveCtx<'_>) -> Self {
        let node_of: BTreeMap<LocalId, usize> = ctx
            .uses
            .functions()
            .enumerate()
            .map(|(node, (function, _))| (function, node))
            .collect();
        let mut calls = vec![Vec::new(); node_of.len()];
        let mut own_read = vec![None; node_of.len()];
        for (node, (_, uses)) in ctx.uses.functions().enumerate() {
            for used in uses {
                match ctx.decl_kind(used.local) {
                    Some(DeclKind::Value) => {
                        let index = ctx.root.by_local.get(&used.local).map(|decl| decl.index);
                        own_read[node] = own_read[node].max(index);
                    }
                    Some(DeclKind::Function) => {
                        if let Some(&callee) = node_of.get(&used.local) {
                            calls[node].push(callee);
                        }
                    }
                    None => {}
                }
            }
        }
        let mut graph = Self {
            node_of,
            calls,
            own_read,
            furthest: Vec::new(),
        };
        graph.furthest = graph.furthest_reads();
        graph
    }

    /// The furthest root position of a value `function` reads, itself or through the functions
    /// it calls; `None` when it reads none.
    pub(super) fn furthest_read(&self, function: LocalId) -> Option<usize> {
        self.node_of
            .get(&function)
            .and_then(|&node| self.furthest[node])
    }

    /// Tarjan's strongly connected components, without recursion: functions that call each
    /// other in a cycle read the same values, and a component is finished only after every
    /// component it calls, so each one's furthest read is its members' own and its callees'.
    fn furthest_reads(&self) -> Vec<Option<usize>> {
        const UNSEEN: usize = usize::MAX;
        let count = self.calls.len();
        let mut order = vec![UNSEEN; count];
        let mut low = vec![0; count];
        let mut on_stack = vec![false; count];
        let mut stack: Vec<usize> = Vec::new();
        let mut furthest: Vec<Option<usize>> = vec![None; count];
        let mut next_order = 0;
        // The walk's own stack: a node, and how many of its calls it has followed.
        let mut walk: Vec<(usize, usize)> = Vec::new();

        for root in 0..count {
            if order[root] != UNSEEN {
                continue;
            }
            walk.push((root, 0));
            while let Some(&(node, followed)) = walk.last() {
                if followed == 0 && order[node] == UNSEEN {
                    // Entering `node`.
                    order[node] = next_order;
                    low[node] = next_order;
                    next_order += 1;
                    stack.push(node);
                    on_stack[node] = true;
                }
                if let Some(&callee) = self.calls[node].get(followed) {
                    walk.last_mut().expect("not empty").1 += 1;
                    if order[callee] == UNSEEN {
                        walk.push((callee, 0));
                    } else if on_stack[callee] {
                        low[node] = low[node].min(order[callee]);
                    }
                    continue;
                }
                walk.pop();
                if let Some(&(caller, _)) = walk.last() {
                    low[caller] = low[caller].min(low[node]);
                }
                if low[node] != order[node] {
                    continue;
                }
                // `node` heads a component: its members are on the stack above it.
                let start = stack
                    .iter()
                    .rposition(|&member| member == node)
                    .expect("a component's head is on the stack");
                let members = stack.split_off(start);
                let mut best = None;
                for &member in &members {
                    on_stack[member] = false;
                    best = best.max(self.own_read[member]);
                    for &callee in &self.calls[member] {
                        // A member's furthest read is still `None`; every other callee's
                        // component is finished.
                        best = best.max(furthest[callee]);
                    }
                }
                for &member in &members {
                    furthest[member] = best;
                }
            }
        }
        furthest
    }
}
