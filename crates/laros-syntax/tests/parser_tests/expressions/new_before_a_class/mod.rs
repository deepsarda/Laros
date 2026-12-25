//! JavaScript's `new` before a class: "Laros has no `new`", and what to write goes by the class. One
//! that Laros has something else for gets that, as in `Set.from(xs)` for `new Set(xs)` (API reference
//! → 3.10 JavaScript globals and what replaces them), and any other "is made by calling its name"
//! (Language specification → Modules → Replaced JavaScript built-ins, rule 1). It's one error at the
//! `new`, whatever the class.

mod advice;
mod below_a_line_that_breaks_off;
mod code_in_the_advice;
mod lines_and_open_brackets;
mod lists_and_sets_with_items;
mod lists_without_repeats;
mod maps_with_entries;
mod names_of_the_file;
mod objects_with_fields;
mod places;
mod records_with_type_arguments;
mod records_written_out;
mod without_a_type;

use laros_diagnostics::messages::S149;

use crate::{Diag, Entry, at, check, diag};

/// What the error at a `new` says to write.
#[derive(Debug, Clone, Copy)]
enum Advice<'a> {
    /// The code that makes the same in Laros.
    Write(&'a str),
    /// The words of the table's row for the class, where the code goes by what it's for.
    Use(&'a str),
    /// The class's name, called.
    Call(&'a str),
    /// Nothing, for the class of this name.
    Without(&'a str),
}

use Advice::{Call, Use, Without, Write};

impl Advice<'_> {
    fn fix(self) -> String {
        match self {
            Write(code) => format!("Write `{code}` instead."),
            Use(words) => format!("Use {words}."),
            Call(code) => format!("Call the class's name: {code}."),
            Without(class) => format!(
                "Write this code without `{class}`: Laros has none, and needs nothing in its place."
            ),
        }
    }
}

const DATE: Advice<'_> = Use("`time.now()` and the date types");
const ERROR: Advice<'_> = Use("`Result`, `?` and `panic`");
/// For a pattern that isn't written out, since "`regex` takes its pattern as a string literal"
/// (Modules → The pattern passed to regex). The same words are for the name as a type.
const PATTERN: Advice<'_> =
    Use("`regex(\"…\")`, with its pattern written out as a string, and its type `Regex`");

/// The one error of a `new` that starts at byte `start`.
fn no_new_at(start: usize, advice: Advice<'_>) -> Diag {
    diag(
        S149 {
            word: "new",
            fix: advice.fix(),
        },
        start..start + "new".len(),
        "new",
    )
}

/// The one error of the `nth` (from 0) `new` of `input`.
fn no_new(input: &str, nth: usize, advice: Advice<'_>) -> Diag {
    no_new_at(at(input, "new", nth).start, advice)
}

/// Asserts that each statement of `input` with a `new` in it, once its lines are joined, shows its first
/// `new` and nothing else, with its advice of `advice`: "A line shows one error". Its lines below the
/// first start with two blanks.
#[track_caller]
fn assert_the_first_new_on_one_line(input: &str, advice: &[Advice<'_>]) {
    let joined = input
        .replace("{\n  ", "{ ")
        .replace(",\n  ", ", ")
        .replace("\n  ?", " ?")
        .replace("\n  ", "");
    let mut advice_left = advice.iter();
    let (mut expected, mut start) = (Vec::new(), 0);
    for line in joined.split_inclusive('\n') {
        if let Some(new) = line.find("new") {
            let advice = advice_left.next().expect("the advice of each statement");
            expected.push(no_new_at(start + new, *advice));
        }
        start += line.len();
    }
    assert_eq!(advice_left.count(), 0, "more advice than statements");
    assert_eq!(check(Entry::Body, &joined).diags, expected, "{joined}");
}
