//! What an error about a missing piece of code marks and says: "Something missing is marked right behind
//! the last token before it, on that token's line. Never at the next token, which may stand on another
//! line and be right" (docs/errors.md → What an error looks like). And that code which goes on over
//! the end of a line misses nothing.
//!
//! In these texts, `«»` stands where a piece is missing, and `«…»` around what the error marks where
//! it's something: a bracket that's never closed, or a sign that doesn't fit.

mod a_comma_behind_a_statement;
mod at_a_lines_end;
mod between_two_items;
mod between_two_parameters;
mod between_two_records;
mod brackets_open_some_lines_above;
mod headers_left_open;
mod in_the_middle_of_other_code;
mod names_and_types;
mod nothing_between_two_brackets;
mod other_signs_in_place_of_the_right_one;
mod said;
mod trees;
mod type_arguments_left_open;

use std::ops::Range;

use laros_diagnostics::Message;

use crate::around::around;
use crate::{Diag, Entry, check, diag, format_diags};

/// What `laros fix` makes of a text with one mistake.
#[derive(Debug, Clone, Copy)]
enum Fix<'a> {
    /// It writes nothing, since only the reader knows what goes there.
    No,
    /// Whatever it writes: hardly anyone writes this, and only the error matters.
    Any,
    /// This text, which has no error. How many spaces it leaves isn't asked.
    To(&'a str),
}

/// `text` without its marks, and what they stand around.
fn unmark(text: &str) -> (String, Range<usize>) {
    let (before, rest) = text.split_once('«').expect("a mark");
    let (marked, after) = rest.split_once('»').expect("the mark's end");
    assert!(!after.contains('«'), "one mark: {text:?}");
    let start = before.len();
    let end = start + marked.len();
    (format!("{before}{marked}{after}"), start..end)
}

/// What's wrong with the errors of `marked`, if anything: there isn't exactly one, where the marks are,
/// which says `says`, or `laros fix` doesn't make `fix` of the text. Its edit is safe where the message
/// has one meaning: an edit isn't "since the message shows several meanings and the edit goes by one of
/// them" (Compiler → Diagnostics → What a diagnostic is, the table of `safe`).
#[track_caller]
fn wrong_errors(entry: Entry, marked: &str, says: &Message, fix: Fix) -> Option<String> {
    let (input, at) = unmark(marked);
    let found = check(entry, &input).diags;
    let report = |what: &str| {
        let mut lines = vec![format!("{marked:?}: {what}"), format!("  meant {says:?}")];
        lines.extend(format_diags(&found).iter().map(|line| format!("  {line}")));
        Some(lines.join("\n"))
    };
    let [error] = &found[..] else {
        return report("not one error");
    };
    let meant = diag(says.clone(), at.clone(), &input[at]);
    let without_its_edit = Diag {
        safe: None,
        not_safe: None,
        over: None,
        ..error.clone()
    };
    if without_its_edit != meant {
        return report("another error");
    }
    if error.written().is_some() && error.safe.is_none() != said::has_several_meanings(says) {
        return report("`safe` is wrong");
    }
    let made = edited(&input, error);
    match (&made, fix) {
        (None, Fix::No) | (_, Fix::Any) => None,
        (Some(made), Fix::To(fixed)) if is_same(made, fixed) => {
            let left = format_diags(&check(entry, made).diags);
            (!left.is_empty()).then(|| format!("{marked:?}: `laros fix` leaves {left:?}"))
        }
        _ => report(&format!("`laros fix` makes {made:?} of it, not {fix:?}")),
    }
}

/// What's wrong with `wrong` in the `§` of `place`, if anything: its errors (see [`wrong_errors`]), or
/// the tree of the code around it, which is the one around `right`. That's correct there, and so is what
/// `laros fix` makes of `wrong`.
#[track_caller]
fn wrong_in(
    (entry, place): (Entry, &str),
    (wrong, right): (&str, &str),
    says: &Message,
    fix: Fix,
) -> Option<String> {
    let put = |code: &str| place.replacen('§', code, 1);
    let marked = put(wrong);
    let found = match fix {
        Fix::No | Fix::Any => wrong_errors(entry, &marked, says, fix),
        Fix::To(fixed) => wrong_errors(entry, &marked, says, Fix::To(&put(fixed))),
    };
    if found.is_some() {
        return found;
    }
    let start = place.find('§').expect("a place for the code");
    let own = start..start + unmark(wrong).0.len();
    let broken = around(&check(entry, &unmark(&marked).0).root(), &own);
    let meant = check(entry, &put(right));
    assert_eq!(meant.diags, [], "{:?}", put(right));
    (broken != around(&meant.root(), &(start..start + right.len())))
        .then(|| format!("{marked:?}: another tree around it than around {right:?}"))
}

/// The text once the edit of `error` is made, if it has one.
fn edited(input: &str, error: &Diag) -> Option<String> {
    let written = error.written()?;
    let mut text = input.to_owned();
    text.replace_range(error.over.clone().unwrap_or(error.at.clone()), written);
    Some(text)
}

/// Whether two texts are the same, but for how many spaces stand between two words, and whether any stand
/// beside a sign or at a line's end.
fn is_same(one: &str, other: &str) -> bool {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let without_spaces = |text: &str| -> Vec<String> {
        text.lines()
            .map(|line| {
                let mut kept = String::new();
                for word in line.split_whitespace() {
                    if kept.ends_with(is_word) && word.starts_with(is_word) {
                        kept.push(' ');
                    }
                    kept.push_str(word);
                }
                kept
            })
            .collect()
    };
    without_spaces(one) == without_spaces(other)
}

/// Asserts that something was tried, and that nothing of it is wrong.
#[track_caller]
fn assert_all_right(tried: impl IntoIterator<Item = Option<String>>) {
    let tried: Vec<Option<String>> = tried.into_iter().collect();
    assert!(!tried.is_empty(), "no text was tried");
    let all = tried.len();
    let wrong: Vec<String> = tried.into_iter().flatten().collect();
    crate::around::assert_none(&wrong, all);
}

#[test]
fn the_marks_of_a_text_give_the_place_between_them() {
    assert_eq!(unmark("x = «»\n"), (String::from("x = \n"), 4..4));
    assert_eq!(unmark("f«(»a\n"), (String::from("f(a\n"), 1..2));
}

#[test]
fn only_spaces_may_differ_in_what_a_fix_makes() {
    assert!(is_same("x = a  <!-- b -->\n", "x = a <!-- b -->\n"));
    assert!(is_same("x = a \r\ny\n", "x = a\r\ny\n"));
    assert!(is_same("f(a )", "f(a)"));
    assert!(!is_same("x = a\ny\n", "x = a y\n"));
    assert!(!is_same("number x = 1", "numberx = 1"));
    assert!(!is_same("f(a)", "f(a,)"));
}
