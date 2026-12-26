//! What `laros fix` writes. Many people take an edit without reading it first, and a safe one asks for
//! no look at all. So every text of these tests that has an error with an edit is read once more with
//! that edit made: the error is gone, and no other one has come, but for one that it hid (see
//! [`HIDDEN`]).

use std::ops::Range;

use laros_diagnostics::Code;

use crate::{Diag, Entry, check_as_written};

/// How much of a text its edits may read again, in bytes. Each reads the whole text, and some texts,
/// which are there for their length, have thousands: of such a one, only the first edit is tried.
const MOST_READ: usize = 16 * 1024;

/// Recovery makes "a run of broken text" one error (Compiler → 10. The front end → The parser →
/// Recovery, rule 1), so where a line has two mistakes, the second may show only once the first is
/// mended. These are the errors with an edit that hide another on their line, and which.
///
/// `<1a>x</1a>`: the first `<` is text, and then the closing tag closes nothing. And a statement with a
/// mistake isn't told too that another one stands before it on its line, or that its `foreach` is none.
/// Behind bare braces, `{ a } b }`, a `}` alone and the block of an `else` are told of once these are gone.
/// And neither the text of a `match` case nor an import's path can hold a value, which shows once its quotes
/// are right. The `/` at the end of `<b id=a/>` may be the value's or the tag's, so whether something closes the
/// element is asked once the value has quotes. What a comment that's never closed swallows may hold the closing
/// tag of an element too, `<p>a <!-- b</p>`, and braces in an element that's never closed are told of once it is.
/// In `if (a) and b {` the `and` stands behind the header, where no operator can, until the parentheses go around
/// both. And an `elif` that goes on with nothing still does once it's an `else if`.
const HIDDEN: [(Code, Code); 16] = [
    (Code::S006, Code::S143),
    (Code::S006, Code::S160),
    (Code::S015, Code::S061),
    (Code::S082, Code::S082),
    (Code::S082, Code::S191),
    (Code::S082, Code::S192),
    (Code::S120, Code::S082),
    (Code::S120, Code::S083),
    (Code::S149, Code::S067),
    (Code::S149, Code::S159),
    (Code::S157, Code::S067),
    (Code::S159, Code::S075),
    (Code::S191, Code::S191),
    (Code::S191, Code::S192),
    (Code::S194, Code::S067),
    (Code::S194, Code::S149),
];

/// Asserts that each edit in `found`, every error of `input`, mends its own error and brings no other: all
/// that's found then was found before.
///
/// An error that isn't in `shown` stands in code that another one is about, and `laros fix` writes its edit
/// only once that one is mended. Until then its edit may bring another error, but only on its own line.
#[track_caller]
pub(crate) fn assert_edits_mend(entry: Entry, input: &str, shown: &[Diag], found: &[Diag]) {
    let edited = found.iter().filter(|diag| diag.written().is_some());
    let tried = MOST_READ / input.len().max(1);
    for mended in edited.take(tried.max(1)) {
        let edit = Edit::of(mended, input);
        let mut text = input.to_owned();
        text.replace_range(edit.replaced.clone(), edit.written);
        let mut left: Vec<&Diag> = found.iter().filter(|diag| *diag != mended).collect();
        for diag in check_as_written(entry, &text).found {
            let was_there = |before: &&Diag| {
                before.code == diag.code
                    && edit.moves_start(before.at.start, diag.at.start)
                    && edit.moves(before.at.end, diag.at.end)
            };
            if let Some(at) = left.iter().position(was_there) {
                left.swap_remove(at);
                continue;
            }
            let is_inside_another = !shown.contains(mended);
            let may_come = HIDDEN.contains(&(mended.code, diag.code))
                || is_inside_another && diag.code != mended.code;
            assert!(
                may_come && edit.is_on_the_line_of(&text, &diag)
                    || edit.makes_code(&text, mended, &diag),
                "the edit of {:?} in {input:?} gives {text:?}, with an error that isn't one of the \
                 others before it: {diag:?}\nbefore: {found:?}",
                mended.code
            );
        }
    }
}

/// The text that an edit writes, and the bytes whose place it takes.
struct Edit<'a> {
    replaced: &'a Range<usize>,
    written: &'a str,
    /// How far on the code that stood there stands in what it writes, where it only writes around that.
    shift: Option<usize>,
}

impl<'a> Edit<'a> {
    fn of(diag: &'a Diag, input: &str) -> Self {
        let replaced = diag.over.as_ref().unwrap_or(&diag.at);
        let written = diag.written().expect("an edit");
        let before = &input[replaced.clone()];
        let shift = written.find(before).filter(|_| !before.is_empty());
        Self {
            replaced,
            written,
            shift,
        }
    }

    /// Whether the byte `before` is at `after` once the edit is made. One inside what it replaces may
    /// be anywhere in what it writes.
    fn moves(&self, before: usize, after: usize) -> bool {
        let Range { start, end } = *self.replaced;
        if let Some(shift) = self.shift
            && (start..=end).contains(&before)
            && after == before + shift
        {
            return true;
        }
        let written = start..=start + self.written.len();
        if before <= start {
            after == before
        } else if before == end {
            // What's missing behind it stands before the space that the edit may write there.
            after == *written.end() || after == start + self.written.trim_end().len()
        } else if before > end {
            after == before - end + written.end()
        } else {
            written.contains(&after)
        }
    }

    /// [`moves`](Self::moves) for where an error starts: one at the code that the edit replaces starts
    /// after the one space that the edit writes to stand apart.
    fn moves_start(&self, before: usize, after: usize) -> bool {
        let space = usize::from(self.written.starts_with(' '));
        self.moves(before, after) || (before == self.replaced.start && after == before + space)
    }

    /// Whether this edit, that of `mended`, makes code of what was a page's text, and `diag` is about that code,
    /// on whatever line it stands. The `@` in front of an `if (a) { b }` does so for all behind it. And a `}` that's
    /// taken out may have stood between two parts of code: `$}{a}`, `if (a) }{ b }`.
    fn makes_code(&self, text: &str, mended: &Diag, diag: &Diag) -> bool {
        let behind = &text[self.replaced.start + self.written.len()..];
        if mended.code == Code::S192 {
            return mended.at.end < diag.at.start;
        }
        let takes_a_brace_out = mended.code == Code::S191 && self.written.is_empty();
        takes_a_brace_out && !behind.starts_with(|next: char| next.is_whitespace() || next == '<')
    }

    /// Whether `diag`, an error of the `text` with this edit made, starts on the line that the edit ends on.
    fn is_on_the_line_of(&self, text: &str, diag: &Diag) -> bool {
        let end = self.replaced.start + self.written.len();
        let between = &text[end.min(diag.at.start)..end.max(diag.at.start)];
        !between.contains('\n')
    }
}

#[test]
#[should_panic(expected = "an error that isn't one of the others before it")]
fn an_edit_that_leaves_its_error_is_found() {
    let input = "x = 'a'\n";
    let mut diags = check_as_written(Entry::Body, input).diags;
    diags[0].safe = Some(String::from("`a`"));
    assert_edits_mend(Entry::Body, input, &diags, &diags);
}

#[test]
#[should_panic(expected = "an error that isn't one of the others before it")]
fn an_edit_that_brings_another_error_is_found() {
    let input = "x = 'a'\ny = ]\n";
    let mut diags = check_as_written(Entry::Body, input).diags;
    diags[0].safe = Some(String::from("]"));
    assert_edits_mend(Entry::Body, input, &diags, &diags);
}

#[test]
#[should_panic(expected = "an error that isn't one of the others before it")]
fn an_edit_of_a_hidden_error_that_leaves_it_is_found() {
    let input = "x = 'a'\n";
    let mut found = check_as_written(Entry::Body, input).found;
    found[0].safe = Some(String::from("`a`"));
    assert_edits_mend(Entry::Body, input, &[], &found);
}

#[test]
#[should_panic(expected = "an error that isn't one of the others before it")]
fn an_edit_of_a_hidden_error_that_brings_one_on_another_line_is_found() {
    let input = "x = 'a'\n";
    let mut found = check_as_written(Entry::Body, input).found;
    found[0].safe = Some(String::from("1\n]\ny = 1"));
    assert_edits_mend(Entry::Body, input, &[], &found);
}
