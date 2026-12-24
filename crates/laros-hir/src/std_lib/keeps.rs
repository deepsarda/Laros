//! The functions a built-in is handed and only keeps, to run later or not at all: an action's
//! task, its `onDone:`, a form's optimistic change. Every other argument is evaluated by the
//! call, which may run a function handed straight to it.
//!
//! What a built-in keeps stands in its row of the table, by its signature in the API reference
//! (10.1 `action(f, by:, label:, onDone:, waiting:)`; 11.1 Forms; 10.6 Showing a change before
//! the server confirms). A form's `start:` isn't kept: it runs as the form is made, and again
//! at each reset. The other options, `label:`, `waiting:` and `afterSubmit:`, take no function.

use super::table::STD_TABLE;

/// How a built-in uses a function it keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeptAs {
    /// The task of an action or a form (Expressions → Calls, rule 7).
    Task,
    /// Handler code: an `onDone:` (Effects and contexts → Contexts).
    Handler,
    /// It answers a question about a value, and is `pure`: the `by:` of an action, an
    /// optimistic change (Effects and contexts → Functions as values).
    Question,
}

/// A parameter whose function is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KeptParam {
    name: &'static str,
    /// Its place in the call when it's passed by position. An option is passed by name only
    /// (Expressions → Calls, rule 3).
    place: Option<usize>,
    pub(crate) kept_as: KeptAs,
}

impl KeptParam {
    const fn at(place: usize, name: &'static str, kept_as: KeptAs) -> Self {
        Self {
            name,
            place: Some(place),
            kept_as,
        }
    }

    const fn option(name: &'static str, kept_as: KeptAs) -> Self {
        Self {
            name,
            place: None,
            kept_as,
        }
    }

    /// Whether the argument at `place`, written with `name` or by position, is this parameter's.
    pub(crate) fn takes(&self, place: usize, name: Option<&str>) -> bool {
        match name {
            Some(name) => self.name == name,
            None => self.place == Some(place),
        }
    }
}

/// What a built-in keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Keeps {
    /// Of its own arguments.
    pub(crate) params: &'static [KeptParam],
    /// Of those of a method chained on what it gives, by the method's name.
    methods: &'static [(&'static str, &'static [KeptParam])],
}

impl Keeps {
    pub(super) const NOTHING: Self = Self {
        params: &[],
        methods: &[],
    };

    pub(super) const ACTION: Self = Self {
        params: &[
            KeptParam::at(0, "f", KeptAs::Task),
            KeptParam::option("by", KeptAs::Question),
            KeptParam::option("onDone", KeptAs::Handler),
        ],
        methods: &[],
    };

    pub(super) const FORM_FOR: Self = Self {
        params: &[
            KeptParam::at(0, "f", KeptAs::Task),
            KeptParam::option("onDone", KeptAs::Handler),
        ],
        methods: &[(
            "optimistic",
            &[KeptParam::at(1, "change", KeptAs::Question)],
        )],
    };

    /// What the method `name` of the value it gives keeps.
    pub(crate) fn of_method(self, name: &str) -> &'static [KeptParam] {
        let method = self.methods.iter().find(|(method, _)| *method == name);
        method.map_or(&[], |(_, params)| params)
    }
}

/// Whether some built-in gives a value whose method `name` keeps a function.
pub(crate) fn is_keeping_method(name: &str) -> bool {
    STD_TABLE
        .iter()
        .any(|entry| !entry.keeps.of_method(name).is_empty())
}
