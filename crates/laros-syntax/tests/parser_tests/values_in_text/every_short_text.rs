//! Every text of up to four pieces, in each place that inserts values: signs, backslashes and what may stand
//! beside them. Each shows what the [model](super::model) of the two rules reads in it, or has the error that
//! the model finds first.

use std::collections::BTreeSet;

use laros_diagnostics::Code;

use super::model::{Mistake, Shown, read};
use super::{PLACES, Seen};
use crate::around::assert_none;

const PIECES: [&str; 12] = [
    "@", "@@", "$", "{", "}", "\\", "\\\\", "{name}", "@{name}", "if (", "a", " ",
];

const LONGEST: usize = 4;

/// Each text once, though `@` and `@` make the same one as `@@`. A `.` ends them all, since a `\` right before
/// the closing quote of a string would write the quote.
fn texts() -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    let mut longest = vec![String::new()];
    for _ in 0..LONGEST {
        longest = longest
            .iter()
            .flat_map(|text| PIECES.map(|piece| format!("{text}{piece}")))
            .collect();
        all.extend(longest.iter().map(|text| format!("{text}.")));
    }
    all
}

/// Whether the compiler finds in a text what the rules say, which is `meant`.
fn is_as_meant(meant: &Result<Vec<Shown>, Mistake>, seen: &Seen) -> bool {
    match (meant, seen.first()) {
        (Ok(shown), None) => *shown == seen.shown,
        (Err(Mistake::Of(code, at)), Some(error)) => seen.is_at(error, *code, *at),
        (Err(Mistake::InCode(at)), Some(error)) => seen.start + at <= error.at.start,
        _ => false,
    }
}

/// Whether the quick fix of a text's first error starts an insertion there, if that's an error about the
/// signs that has one. `\@{name}` would have no error either, but inserts nothing. A `}` alone is taken out.
fn quick_fix_starts_an_insertion(seen: &Seen) -> bool {
    let signs = [Code::S191, Code::S193];
    let error = seen
        .first()
        .filter(|error| signs.contains(&error.code) && error.text != "}");
    let Some((error, written)) = error.and_then(|error| Some((error, error.written()?))) else {
        return true;
    };
    let from = error.over.as_ref().unwrap_or(&error.at).start;
    let before = &seen.input[seen.start..from];
    // What's written right behind an open `@{` has its `}` already.
    let is_in_an_insertion = before.ends_with("@{")
        && read(seen.kind, before) == Err(Mistake::InCode(before.len() - "@{".len()));
    let behind = if is_in_an_insertion { "}" } else { "" };
    let fixed = format!("{before}{written}{behind}");
    match read(seen.kind, &fixed) {
        Ok(shown) => matches!(shown.last(), Some(Shown::Value(_))),
        // It writes the `@{` alone, and the code behind it is there already.
        Err(mistake) => mistake == Mistake::InCode(from - seen.start),
    }
}

/// Whether `text` has a `\\` with no sign behind it. That's one `\` in a string, and two elsewhere.
fn has_an_escape_only_of_strings(text: &str) -> bool {
    text.match_indices("\\\\").any(|(at, _)| {
        let behind = text[at..].trim_start_matches('\\');
        !behind.starts_with(['@', '{', '}'])
    })
}

#[test]
fn each_text_shows_what_the_two_rules_say_and_the_same_in_every_place() {
    let texts = texts();
    let mut wrong = Vec::new();
    for text in &texts {
        let mut shown: Option<Vec<Shown>> = None;
        for place in &PLACES {
            let seen = place.see(text);
            let meant = read(place.kind, text);
            let mut tell = |what: &str| {
                wrong.push(format!(
                    "{what}: {:?}\n  meant {meant:?}\n  shows {:?}\n  {:?}",
                    seen.input, seen.shown, seen.diags
                ));
            };
            if !is_as_meant(&meant, &seen) {
                tell("not what the rules say");
            }
            if !quick_fix_starts_an_insertion(&seen) {
                tell("a quick fix that inserts nothing");
            }
            if seen.diags.is_empty() && !has_an_escape_only_of_strings(text) {
                if shown.as_ref().is_some_and(|before| *before != seen.shown) {
                    tell("not what another place shows");
                }
                shown = Some(seen.shown);
            }
        }
    }
    assert_none(&wrong, texts.len() * PLACES.len());
}
