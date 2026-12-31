//! Choosing which of a file's errors people see: one for a line (docs/errors.md → One error for a line).
//!
//! Each stage hands over every mistake it finds, and here alone one is left out because another says
//! it. So a mistake is never found without an error: **where something was found, something is shown.**

use std::cmp::Reverse;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashSet};

use laros_base::{TextRange, TextSize};

use crate::messages::{T017, T018, T019};
use crate::words::Place;
use crate::{Arg, Diagnostic, LineMap, NoteId, Severity};

/// Which error of a line is shown: one of the first kind that it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    /// The code isn't written as Laros is.
    Writing,
    /// What the code means, like a name that nothing declares. It may only follow from how it's written.
    Meaning,
    /// Which types meet in it. That may only follow from a name. One that starts at an unknown name doesn't: the types
    /// say nothing about what's unknown, so they know more there, like that `Slow` in `Slow x` is a case.
    Types,
    /// What code does when it runs: what it may not do there, and a failure that nothing is said about. Only right code
    /// runs, so each of the others counts more.
    Running,
}

impl Rank {
    fn of(error: &Diagnostic) -> Self {
        // `lambda v: v + 1` is another language's, though only the name lookup finds the word.
        if has_a_row(error) || error.code().is_syntax() {
            Self::Writing
        } else if error.code().is_of_types() {
            Self::Types
        } else if error.code().is_of_effects() || error.code().is_of_failures() {
            Self::Running
        } else {
            Self::Meaning
        }
    }
}

/// The errors of one file to show, of all that were `found` in it, in the order of its lines. `range`
/// gives the text that one is about, and `lines` are the file's.
///
/// - **A line has one**, of those that start there. How the code is written comes before what it means,
///   that before its types, and what code does when it runs comes last. Then it's the one that starts first,
///   with something missing before what follows it, then the longest. Of two about the same text it's the one from the words, then the one
///   found first. One that [yields](Diagnostic::yields) gives way to the row of a name behind it:
///   `new Date()` is about the `Date`.
/// - **An error about how the code is written stands for what's inside its text**, on the lines below too.
///   One about what the code means, like an unknown name, stands for nothing: not for how that text is
///   written, and not for another name in it.
/// - **One that [repeats](Diagnostic::repeats) another** is shown only where nothing else was found.
/// - **Of the uses of a name that one change elsewhere mends,** like an import, the first that a line has room
///   for is shown.
/// - **One about what a call gives,** like an `Async` that isn't here yet, gives way where the call itself may not stand.
/// - **Any other one about no text**, like a file's name, is always shown, before the others.
#[must_use]
pub fn one_per_line(
    found: Vec<Diagnostic>,
    range: impl Fn(&Diagnostic) -> Option<TextRange>,
    lines: &LineMap,
) -> Vec<Diagnostic> {
    let all_repeat = found.iter().all(|error| error.repeats);
    let mut shown = Vec::new();
    let mut placed = Vec::new();
    for error in found {
        if error.repeats && !all_repeat {
            continue;
        }
        match range(&error) {
            None => shown.push(error),
            Some(range) => placed.push((Rank::of(&error), range, error)),
        }
    }
    let refused = placed
        .iter()
        .filter(|(.., error)| error.code().is_of_effects());
    let refused: HashSet<TextRange> = refused.map(|&(_, range, _)| range).collect();
    placed.retain(|(_, range, error)| {
        !(refused.contains(range) && is_about_what_a_call_gives(error))
    });
    let of_names = placed
        .iter()
        .filter(|(.., error)| error.code().is_of_names());
    let names: HashSet<TextSize> = of_names.map(|(_, range, _)| range.start()).collect();
    for (rank, range, _) in &mut placed {
        if *rank == Rank::Types && names.contains(&range.start()) {
            *rank = Rank::Meaning;
        }
    }
    placed.sort_by_key(|(rank, range, error)| {
        let (is_there, end) = (!range.is_empty(), Reverse(range.end()));
        let is_warning = error.code().row().severity == Severity::Warning;
        (
            is_warning,
            *rank,
            range.start(),
            is_there,
            end,
            !has_a_row(error),
        )
    });
    // The text of those that are inside no other: each ends after the one before, and starts no earlier.
    let mut outer: Vec<TextRange> = Vec::new();
    let mut of_line = BTreeMap::new();
    let mut mended: HashSet<(Arg, Vec<Arg>)> = HashSet::new();
    for (rank, range, error) in placed {
        let before = outer.partition_point(|text| text.start() <= range.start());
        if before > 0 && is_inside(range, outer[before - 1]) {
            continue;
        }
        if rank == Rank::Writing {
            outer.push(range);
        }
        let mends = what_mends_every_use(&error);
        if mends.as_ref().is_some_and(|mends| mended.contains(mends)) {
            continue;
        }
        let (line, _) = lines.to_code_point_1based(range.start());
        match of_line.entry(line) {
            Entry::Vacant(line) => {
                line.insert(error);
                mended.extend(mends);
            }
            Entry::Occupied(mut first) if first.get().yields && is_of_a_name(&error) => {
                first.insert(error);
            }
            Entry::Occupied(_) => {}
        }
    }
    shown.extend(of_line.into_values());
    shown
}

/// Whether what `error` says is a row of the [words](crate::words).
const fn has_a_row(error: &Diagnostic) -> bool {
    error.message.row().is_some()
}

/// Whether `error` says that what's wanted is still inside what a call gives, or that nobody looks at that.
fn is_about_what_a_call_gives(error: &Diagnostic) -> bool {
    let rows = [
        &T017::DroppedResult,
        &T017::DroppedWithoutCaller,
        &T018::NotHereYet,
        &T019::StillInResult,
    ];
    rows.iter().any(|row| error.message.is(row))
}

/// Whether `error` is the row of a name: of JavaScript's `Date`, or of React's `useState`.
fn is_of_a_name(error: &Diagnostic) -> bool {
    let row = error.message.row();
    row.is_some_and(|row| matches!(row.row().place, Place::Name | Place::CalledName))
}

/// The name that `error` is about and the changes its help offers for it, where each of them mends every use of
/// the name in the file, since it's made elsewhere.
fn what_mends_every_use(error: &Diagnostic) -> Option<(Arg, Vec<Arg>)> {
    let Some(Arg::Note(NoteId::Lines, help)) = error.message.word("ways") else {
        return None;
    };
    let is_elsewhere = |line: &&Arg| {
        matches!(
            line,
            Arg::Note(
                NoteId::ImportFromFile
                    | NoteId::ImportUnderAnotherName
                    | NoteId::ExportItThere
                    | NoteId::ExposeToEveryone
                    | NoteId::CallItOnTheServer
                    | NoteId::MoveToOwnFile
                    | NoteId::TestItThere
                    | NoteId::MoveTheImplTo,
                _
            )
        )
    };
    let changes: Vec<Arg> = help.iter().filter(is_elsewhere).cloned().collect();
    let name = error.message.word("name")?.clone();
    (!changes.is_empty()).then_some((name, changes))
}

/// Whether `range` lies in the text of an error, `outer`. What's missing right behind that doesn't.
fn is_inside(range: TextRange, outer: TextRange) -> bool {
    outer.contains_range(range) && range.start() < outer.end()
}
