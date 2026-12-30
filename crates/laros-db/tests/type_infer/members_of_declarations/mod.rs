//! The members of what a project declares itself: a store, a collection, a metric, a cookie, and the id that code
//! without a visitor gives an owner.

mod collections;
mod cookies;
mod metrics;
mod owned_ids;
mod stores;
mod stores_after_a_test;
mod stores_rendered;

use laros_diagnostics::messages::{T014, T015};

use crate::programs::{Says, does_not_fit};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

/// A member with a name that isn't like any other.
fn no_member(ty: &'static str, name: &'static str) -> Says {
    T014::NoSuchMember { ty, name }.into()
}

/// A member whose name is a slip of another one.
fn near_member(ty: &'static str, name: &'static str, near: &'static str) -> Says {
    T014::Near { ty, name, near }.into()
}

/// A member called as in another language.
fn foreign_member(owner: &'static str, foreign: &'static str, member: &'static str) -> Says {
    T014::ForeignMember {
        owner,
        foreign,
        member,
    }
    .into()
}

fn may_be_null(inner: &'static str, name: &'static str) -> Says {
    T014::NullableReceiver { inner, name }.into()
}

fn missing_argument(callee: &'static str, name: &'static str) -> Says {
    T015::MissingArg { callee, name }.into()
}
