//! Laros programs kept as text files, each with what the compiler must say about it. They stand in the
//! crate's folder `programs/`:
//!
//! - `words/` has the [`words`] and signs of other languages, by the place where they stand: a
//!   program that's wrong, with the part that its one error marks, the program put right, and correct
//!   code that looks like it.
//! - `mistakes/` has the common [`mistakes`], each with every error that's wanted, and the program put
//!   right.
//! - `recorded/` has [recorded texts](assert_as_recorded), each with whether it's correct.
//! - `waiting/` has the lists of the words and mistakes that aren't done yet ([`Waiting`]), and of the
//!   mistakes that have no lookalike yet ([`assert_lookalikes`]).
//! - `frames.txt` has the code that stands around many of the programs, so that each shows only the
//!   lines that matter.
//! - `strings.txt` has the strings of tests that are gone, for the random tests.
//!
//! # A file of words or mistakes
//!
//! ```text
//! What this file holds. Everything above the first `===` is only for the reader.
//!
//! === statement: elif, elsif, elseif
//! --- wrong, in a function
//! if (a > b) {
//! } «§» (a > 1) {
//! }
//! --- after the quick fix
//! if (a > b) {
//! } else if (a > 1) {
//! }
//! --- lookalike, lib/a.lr
//! function number f(number §) { return § + 1 }
//! ```
//!
//! - **`===` starts a block.** Behind it stands the place and its words, or a mistake's title. A word
//!   with its place is a row of the words table, so it says which error is wanted. The lines below it,
//!   up to the first program, are notes.
//! - **`---` starts a program.** Behind the `,` stands its file, or a frame. The first one stands in
//!   `lib/a.lr` if it names none, and each other one in the same place as the first.
//! - **`--- with lib/b.lr`** adds a file to the program above it. A program with no such file of its
//!   own, and in the first one's place, has the first one's.
//! - **`--- after the quick fix`** is the wrong program above it once the reader has taken the quick
//!   fix of its error, or of each error of a mistake. If it isn't there, no quick fix is wanted. It
//!   stands in for the corrected program, so it has no error left. Where one is left, there's a
//!   `--- left by the quick fix` in its place.
//! - **`Row: E1.`** in the notes of a mistake says that it's a program for that error of
//!   `docs/graph-plan.md`. An error may have several, and a mistake several such lines. Once all of an
//!   error's programs hold, its line leaves the list `left.txt` of the tests of the graph.
//! - **`§`** is each of the block's words in turn.
//! - **`«…»`** is the part that the word's error marks. A mistake may have them too: none, or one for
//!   each error, on its line. A `«»` with nothing in it is where something is missing.
//! - **`‹U+00A0›`** is the character with that number, for one that nobody can see.
//! - **`--- lookalike`** is a correct program that looks like the wrong one. A word has at least one, and
//!   so has a mistake, but for the old ones on the list `waiting/mistakes_without_a_lookalike.txt`.
//! - **`!!`** is an error of the line above it, of a mistake. Above the first line it's an error of the
//!   whole file. It names the error's [`Message`] and what's filled in, never the text: that stands
//!   once, in the snapshot of all messages. For a word of another language it names the row, as its
//!   block in `words/` starts. A value with a `, ` in it stands on a line of its own:
//!
//! ```text
//! !! G001.near  block: config, name: publicUlr, near: publicUrl
//! !! statement: elif
//! !! G002.one-home  name: enabled, home: offline
//! !!   example: offline { enabled: true, fallback: "/offline" }
//! ```
//!
//! A mistake in one of the files ends the test, with the file and the line.

mod blocks;
mod message;
mod mistakes;
mod project;
mod recorded;
#[cfg(test)]
mod tests;
mod texts;
mod waiting;
mod words;

use std::path::PathBuf;

pub use blocks::{At, Block, Section, blocks_of};
pub use message::Message;
pub use mistakes::{Mistake, Wanted, mistakes};
pub use project::Project;
pub use recorded::assert_as_recorded;
pub(crate) use texts::{code_of_programs, kept_strings};
pub use waiting::{Outcome, Waiting, assert_lookalikes, assert_on_the_list};
pub use words::{WordPrograms, Wrong, words};

/// The folder of the programs.
fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("programs")
}

/// Whether the tests write down what they find: the lists of what's [waiting](Waiting), without what's
/// done. `LAROS_UPDATE_RECORDS=1` says so.
#[must_use]
pub fn updates_records() -> bool {
    std::env::var_os("LAROS_UPDATE_RECORDS").is_some_and(|value| value == "1")
}

/// `line` with each `‹U+00A0›` as the character it names.
fn with_characters(line: &str) -> String {
    let mut parts = line.split("‹U+");
    let mut text = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let named = part.split_once('›').and_then(|(number, rest)| {
            let number = u32::from_str_radix(number, 16).ok()?;
            Some((char::from_u32(number)?, rest))
        });
        let (c, rest) = named.unwrap_or_else(|| panic!("a `‹U+…›` names no character: {line:?}"));
        text.push(c);
        text.push_str(rest);
    }
    text
}

/// `line` with what its `\n`, `\r`, `\t` and `\\` stand for.
fn unescaped(line: &str) -> String {
    let mut text = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        text.push(match c {
            '\\' => match chars.next() {
                Some('n') => '\n',
                Some('r') => '\r',
                Some('t') => '\t',
                Some('\\') => '\\',
                other => panic!("`\\` before {other:?} stands for nothing in {line:?}"),
            },
            c => c,
        });
    }
    text
}
