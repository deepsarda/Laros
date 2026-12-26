//! The errors about a type and a name, which are the same wherever the two can stand: a name with no type
//! (`S103`), one with its type behind it (`S104`), and the two in front of a function's parentheses with no
//! `function` there (`S196`). A sign of another language behind a type has the error of its row (`S152`).

use std::ops::Range;

use laros_diagnostics::{
    Message,
    messages::{S103, S104, S196},
    words::Place,
};

use crate::{Diag, at, diag, of_word};

/// The error at the `nth` `name`, a variable's or a parameter's, which has no type.
pub(crate) fn no_type(input: &str, name: &str, nth: usize) -> Diag {
    diag(
        S103::VariableOrParameter { name },
        at(input, name, nth),
        name,
    )
}

/// The one error over `written`, all of which stands in one pair of parentheses: none of the `names` in it has
/// a type, and the first of them is `first`.
pub(crate) fn no_types(names: &str, first: &str, at: Range<usize>, written: &str) -> Diag {
    diag(S103::Several { names, first }, at, written)
}

/// The error at the function called `name`, which doesn't say what it gives back, where a `return` in it has
/// a value.
pub(crate) fn no_return_type(at: usize, name: &str) -> Diag {
    diag(S103::FunctionWithAValue { name }, at..at + name.len(), name)
}

/// The same, where no `return` in it has one. The quick fix writes `void`.
pub(crate) fn no_void(at: usize, name: &str) -> Diag {
    let message = S103::FunctionWithNothing { name };
    diag(message, at..at + name.len(), name).safe_over(at..at, "void ")
}

/// The error over `written`, a name with its type behind it, which starts at `start`. `right` is the two in
/// Laros, as the quick fix swaps them.
pub(crate) fn type_behind(start: usize, written: &str, right: &str) -> Diag {
    let message = if is_one_word(written) {
        Message::from(S104::Variable { right })
    } else {
        S104::VariableWithALongerType {}.into()
    };
    diag(message, start..start + written.len(), written).safe(right)
}

/// The same with a type that Laros doesn't have, so there's nothing to swap.
pub(crate) fn no_type_of_laros_behind(start: usize, written: &str) -> Diag {
    diag(
        S104::VariableWithALongerType {},
        start..start + written.len(),
        written,
    )
}

/// Whether the type in `written`, a name with its type behind it, is one name: `string` or `string?`.
fn is_one_word(written: &str) -> bool {
    let (_, ty) = written.split_once([':', ' ']).expect("a type");
    ty.trim_start_matches([':', ' '])
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '?')
}

/// The error at the marked sign of another language in `ty`, a type that starts at `start`, like
/// `string«[]»?`. `right` is the type in Laros, which the quick fix leaves there.
pub(crate) fn sign_behind(start: usize, ty: &str, right: &str) -> Diag {
    let (before, sign, after) = around_the_mark(ty);
    let error = joined_types(start, ty);
    let end = error.at.end + after.len();
    let before = before.trim_end();
    match right.strip_prefix(before) {
        // In `string «| null»` only what stands behind the `string` changes.
        Some(behind) if sign != "[]" => error.safe_over(start + before.len()..end, behind),
        _ => error.safe_over(start..end, right),
    }
}

/// The same at a sign that has no quick fix, like the `|` in `string «|» number`.
pub(crate) fn joined_types(start: usize, ty: &str) -> Diag {
    let (before, sign, _) = around_the_mark(ty);
    let start = start + before.len();
    of_word(sign, Place::BehindType, start..start + sign.len())
}

/// What stands before the mark in `ty`, in it, and behind it.
fn around_the_mark(ty: &str) -> (&str, &str, &str) {
    let (before, rest) = ty.split_once('«').expect("a mark");
    let (sign, after) = rest.split_once('»').expect("the mark's end");
    (before, sign, after)
}

/// The error over `written`, the type and the name of a function without the word `function`, which the quick
/// fix writes.
pub(crate) fn no_word_function(input: &str, written: &str) -> Diag {
    no_word_function_at(at(input, written, 0).start, written)
}

/// The same over `written`, which starts at `start`.
pub(crate) fn no_word_function_at(start: usize, written: &str) -> Diag {
    let at = start..start + written.len();
    diag(S196::FunctionWithoutItsWord {}, at, written).safe_over(start..start, "function ")
}
