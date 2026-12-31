//! What code reads of a live value beside its data: whether a read is slow, how an action is doing, what a stream has
//! sent so far (Compiler → 13. The fact engine → Key).

use laros_base::ItemKey;

use super::{LibraryFile, LibraryOwner, StdId};

/// A part of a live value that isn't its data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StatusPart {
    /// How it's doing, which changes in the browser: `p.slow`, `add.status`.
    Detail,
    /// What a stream has sent so far, `p.partial`. The server that runs it knows it, and nothing in the browser changes
    /// it.
    Sent,
}

/// The fields of the live types, and of the records that their cases hold. Data has no row: what `Done` gives, and what
/// a run was started with.
const TABLE: &[(&str, &str, StatusPart)] = &[
    ("Action Form", "status", StatusPart::Detail),
    ("Async", "partial", StatusPart::Detail),
    (
        "Async Stream",
        "attempt freshness slow upload why",
        StatusPart::Detail,
    ),
    ("Draft", "conflict", StatusPart::Detail),
    ("Field", "check", StatusPart::Detail),
    ("Stream", "partial", StatusPart::Sent),
];

impl StatusPart {
    /// What the `field` of the live type `of` is, or of a record that one of its cases holds. `None` for data.
    #[must_use]
    pub fn of(of: StdId, field: &str) -> Option<Self> {
        let is_in = |names: &str, name: &str| names.split(' ').any(|it| it == name);
        let mut rows = TABLE.iter();
        let row = rows.find(|(types, fields, _)| is_in(types, of.name()) && is_in(fields, field));
        row.map(|(_, _, part)| *part)
    }

    /// The same for the `field` of `record`, which the library's file of a live type declares: `slow` of what
    /// `Pending(p)` holds.
    #[must_use]
    pub fn in_record(record: &ItemKey, field: &str) -> Option<Self> {
        let LibraryOwner::Std(of) = LibraryFile::at(&record.file)?.owner() else {
            return None;
        };
        Self::of(of, field)
    }
}
