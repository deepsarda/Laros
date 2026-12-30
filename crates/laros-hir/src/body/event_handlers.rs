//! Pure HIR classification of event-handler inner bodies.
//!
//! Both name resolution (initializer ordering) and [`crate::compute_body_kinds`] share
//! [`Body::event_handler_bodies`] as the single source of truth for which lambdas run on an
//! element event rather than during render.

use std::collections::BTreeSet;

use super::model::{AttrPrefix, AttrValue, Body, Expr, InnerBodyId};

impl Body {
    /// Returns every inner body reachable as an event handler from an `on:` attribute's value: each
    /// lambda among the values it may turn out to be ([`Body::values_of`]).
    #[must_use]
    pub fn event_handler_bodies(&self) -> BTreeSet<InnerBodyId> {
        let mut out = BTreeSet::new();
        for (_, element) in self.elements.iter() {
            for attr in &element.attrs {
                if attr.prefix == AttrPrefix::On
                    && let AttrValue::Value(expr) = attr.value
                {
                    for value in self.values_of(expr) {
                        if let Expr::Lambda(inner) = self.exprs[value] {
                            out.insert(inner);
                        }
                    }
                }
            }
        }
        out
    }
}
