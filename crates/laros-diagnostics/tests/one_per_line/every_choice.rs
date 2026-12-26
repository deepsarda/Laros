//! Every combination of up to three errors, against the rule said in the plainest way.

use std::cmp::Reverse;

use laros_diagnostics::{
    Anchor, Diagnostic,
    words::{self, Place},
};

use crate::{Code, anchor, choose, error, error_at, file, repeating};

/// The rule said in the plainest way: which of `found` are shown.
fn by_the_rule(found: &[Diagnostic], text: &str) -> Vec<Diagnostic> {
    let place = |error: &Diagnostic| {
        let range = error.anchor.direct_range().expect("a text");
        (usize::from(range.start()), usize::from(range.end()))
    };
    let of_writing = |error: &Diagnostic| error.code() != laros_diagnostics::Code::F007;
    let is_word = |error: &Diagnostic| error.message.row().is_some();
    let is_name = |error: &Diagnostic| {
        let place = error.message.row().map(|row| row.row().place);
        matches!(place, Some(Place::Name | Place::CalledName))
    };
    let line = |error: &Diagnostic| text[..place(error).0].matches('\n').count();
    let counts: Vec<&Diagnostic> = if found.iter().all(|error| error.repeats) {
        found.iter().collect()
    } else {
        found.iter().filter(|error| !error.repeats).collect()
    };
    let (of_no_text, counts): (Vec<&Diagnostic>, Vec<&Diagnostic>) = counts
        .into_iter()
        .partition(|error| error.anchor.direct_range().is_none());
    let stands_for = |(n, outer): (usize, &Diagnostic), (m, inner): (usize, &Diagnostic)| {
        let ((from, to), (start, end)) = (place(outer), place(inner));
        let is_missing_before = start == end && start == from && of_writing(inner);
        let covers = from <= start && end <= to && start < to && !is_missing_before;
        let is_the_same = (from, to) == (start, end);
        let comes_first = (!is_word(outer), n) < (!is_word(inner), m);
        of_writing(outer) && covers && (!is_the_same || !of_writing(inner) || comes_first)
    };
    let alone: Vec<&Diagnostic> = counts
        .iter()
        .enumerate()
        .filter(|&(m, inner)| {
            !counts
                .iter()
                .enumerate()
                .any(|(n, outer)| n != m && stands_for((n, outer), (m, inner)))
        })
        .map(|(_, error)| *error)
        .collect();
    let of_lines = (0..=text.matches('\n').count()).filter_map(|of| {
        let on_it = alone.iter().filter(|error| line(error) == of);
        // The first of those that are equal, as `min_by_key` gives it.
        let order = |error: &&&Diagnostic| {
            let (start, end) = place(error);
            let is_there = start != end;
            (
                !of_writing(error),
                start,
                is_there,
                Reverse(end),
                !is_word(error),
            )
        };
        let first = on_it.clone().min_by_key(order)?;
        let name = on_it.filter(|error| is_name(error)).min_by_key(order);
        Some(if first.yields {
            name.unwrap_or(first)
        } else {
            first
        })
    });
    of_no_text
        .into_iter()
        .chain(of_lines.copied())
        .cloned()
        .collect()
}

/// Up to three errors, each with every text there is in two short lines and an empty one: within one
/// another, side by side, overlapping, over the line's end and empty, in every order, and beside one about
/// the whole file.
#[test]
fn every_choice_among_three_errors_follows_the_rule() {
    let text = "ab\nc\n";
    let mut errors = Vec::new();
    for start in 0..=text.len() {
        for end in start..=text.len() {
            let written = error_at(Code::S020, start, end);
            errors.push(repeating(written.clone()));
            errors.push(written);
            errors.push(error_at(Code::F007, start, end));
        }
    }
    let of_the_file = error(Code::F059, Anchor::File(file()));
    errors.push(repeating(of_the_file.clone()));
    errors.push(of_the_file);
    assert_eq!(errors.len(), 65);
    let hidden = assert_every_choice_follows_the_rule(&errors, text);
    assert!(hidden > 100_000, "{hidden}");
}

/// The same with rows of the words: one that gives way to a name, a name, and one that's neither. Each
/// stands at every text of a short line and of the start of the next one.
#[test]
fn every_choice_among_three_errors_of_which_some_are_words_follows_the_rule() {
    let text = "ab\n";
    let row = |word, place| words::row(word, place).expect("a row");
    let of_words = [
        (row("new", Place::Before), "new"),
        (row("Date", Place::Name), "Date"),
        (row("typeof", Place::Before), "typeof"),
    ];
    let mut errors = Vec::new();
    for start in 0..=text.len() {
        for end in start..=text.len() {
            errors.push(error_at(Code::S020, start, end));
            errors.push(error_at(Code::F007, start, end));
            errors.extend(
                of_words.map(|(row, word)| Diagnostic::of_word(row, word, anchor(start, end))),
            );
        }
    }
    assert_eq!(errors.len(), 50);
    let hidden = assert_every_choice_follows_the_rule(&errors, text);
    assert!(hidden > 50_000, "{hidden}");
}

/// Asserts that of each one, two and three of `errors`, in every order, those are shown that the rule
/// says, and gives how often one was hidden.
fn assert_every_choice_follows_the_rule(errors: &[Diagnostic], text: &str) -> u32 {
    let mut hidden = 0_u32;
    let mut assert_chosen = |found: Vec<Diagnostic>| {
        let expected = by_the_rule(&found, text);
        assert!(!expected.is_empty(), "{found:?}");
        hidden += u32::from(expected.len() < found.len());
        assert_eq!(choose(found.clone(), text), expected, "{found:?}");
    };
    for a in errors {
        assert_chosen(vec![a.clone()]);
        for b in errors {
            assert_chosen(vec![a.clone(), b.clone()]);
            for c in errors {
                assert_chosen(vec![a.clone(), b.clone(), c.clone()]);
            }
        }
    }
    hidden
}
