//! An error that a test expects: where it is, what it says, and what `laros fix` writes for it.

use std::ops::Range;

use laros_diagnostics::{
    Anchor, Arg, Change, Code, Diagnostic, Message, NoSource, NoteId, messages::S007, words,
};

use crate::{Entry, check, test_file};

/// One syntax error, as tests assert it: its code, its anchor and the source text under it,
/// the rendered message and fix line, and the replacement `laros fix` writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Diag {
    pub(crate) code: Code,
    pub(crate) at: Range<usize>,
    pub(crate) text: String,
    pub(crate) message: String,
    pub(crate) fix: String,
    pub(crate) safe: Option<String>,
    /// The replacement, where it isn't safe: "the program does something else after the edit" (Compiler →
    /// Diagnostics → What a diagnostic is, the table of `safe`).
    pub(crate) not_safe: Option<String>,
    /// The bytes that the replacement takes the place of, where they aren't the anchor's.
    pub(crate) over: Option<Range<usize>>,
}

/// An expected diagnostic with no safe replacement, which says `message`. It has the message's own
/// words, and what the words stand in is written out once, in `all_messages` of `laros-diagnostics`.
pub(crate) fn diag(message: impl Into<Message>, at: Range<usize>, text: &str) -> Diag {
    let message = message.into();
    let (code, says, help) = (
        message.code(),
        message.text(&NoSource),
        message.help(&NoSource),
    );
    diag_in_full(code, at, text, &says, &help)
}

/// An expected diagnostic with no safe replacement, with its sentences as a test writes them.
pub(crate) fn diag_in_full(
    code: Code,
    at: Range<usize>,
    text: &str,
    message: &str,
    fix: &str,
) -> Diag {
    Diag {
        code,
        at,
        text: text.to_owned(),
        message: message.to_owned(),
        fix: fix.to_owned(),
        safe: None,
        not_safe: None,
        over: None,
    }
}

/// The error about `word`, of another language, at `at`: what its row for the `place` says, with the edit
/// that puts another word in its place where the row has one. Of a `!(`, the `!` is marked.
pub(crate) fn of_word(word: &str, place: words::Place, at: Range<usize>) -> Diag {
    let anchor = Anchor::File(test_file());
    let error = Diagnostic::of_known_word(word, place, anchor);
    let edit = error.edit.as_ref().map(|edit| {
        let [Change::Text { text, .. }] = &edit.changes[..] else {
            panic!("a swap of {word:?} is one change: {edit:?}")
        };
        (text.clone(), edit.safe)
    });
    let written = |safe| {
        edit.clone()
            .filter(|edit| edit.1 == safe)
            .map(|edit| edit.0)
    };
    Diag {
        safe: written(true),
        not_safe: written(false),
        ..diag(error.message, at, word.trim_end_matches(['(', '[']))
    }
}

/// [`of_word`] where the text at `start` has `written` for `word`: the row is the word's, and what it says has
/// the reader's spelling.
pub(crate) fn of_misspelled_word(
    written: &str,
    word: &str,
    place: words::Place,
    start: usize,
) -> Diag {
    let row = words::row(word, place).expect("a word of the table");
    let says = Message::of_word(row, written);
    let says = diag(says, start..start + written.len(), written);
    Diag {
        message: says.message,
        fix: says.fix,
        text: says.text,
        ..of_word(word, place, says.at)
    }
}

/// The error at the `nth` `-` of `input`, which starts the line below a complete one, and says `message`. Its
/// quick fix moves the `-` to the end of the line above.
pub(crate) fn minus_below(input: &str, nth: usize, message: impl Into<Message>) -> Diag {
    let minus = at(input, "-", nth);
    let above = input[..minus.start].trim_end().len();
    let behind = &input[minus.end..];
    let value = minus.end + (behind.len() - behind.trim_start().len());
    let moved = format!(" -{}", &input[above..minus.start]);
    diag(message, minus, "-").not_safe_over(above..value, &moved)
}

/// The error of `comment`, written at byte `start` as another language writes one. Its sign is marked.
pub(crate) fn refused_comment(start: usize, comment: &str) -> Diag {
    let sign = if comment.starts_with('#') {
        "#"
    } else {
        &comment[.."//".len()]
    };
    of_word(sign, words::Place::Comment, start..start + sign.len())
}

/// [`refused_comment`], for one that `laros fix` writes as `right`.
pub(crate) fn mended_comment(start: usize, comment: &str, right: &str) -> Diag {
    let error = refused_comment(start, comment);
    let whole = start..start + comment.len();
    if whole == error.at {
        error.safe(right)
    } else {
        error.safe_over(whole, right)
    }
}

/// The error of the string that the `nth` `"` of `input` starts, and that its line never closes. The quick fix
/// writes the missing `"` at the line's end, unless the line ends as code does.
pub(crate) fn string_left_open(input: &str, nth: usize) -> Diag {
    let quote = at(input, "\"", nth);
    let line = input[quote.end..].lines().next().unwrap_or_default();
    let before_a_comment = line.split("<!--").next().unwrap_or_default();
    let end = quote.end + before_a_comment.trim_end().len();
    let error = diag(S007::MissingQuote {}, quote.clone(), "\"");
    if end == quote.end || input[..end].ends_with([')', ']', '}', '{', ',', ';']) {
        return error;
    }
    error.not_safe_over(end..end, "\"")
}

impl Diag {
    /// The same diagnostic, with the safe replacement `laros fix` writes over its anchor.
    pub(crate) fn safe(mut self, replacement: &str) -> Self {
        self.safe = Some(replacement.to_owned());
        self
    }

    /// The same diagnostic, with the safe replacement `laros fix` writes over `range`, which isn't
    /// its anchor.
    pub(crate) fn safe_over(self, range: Range<usize>, replacement: &str) -> Self {
        assert_ne!(range, self.at, "`safe` is for the anchor");
        Self {
            over: Some(range),
            ..self.safe(replacement)
        }
    }

    /// The same diagnostic, with a replacement over its anchor that changes what the program does.
    pub(crate) fn not_safe(mut self, replacement: &str) -> Self {
        self.not_safe = Some(replacement.to_owned());
        self
    }

    /// [`not_safe`](Self::not_safe), with the replacement over `range`, which isn't the anchor.
    pub(crate) fn not_safe_over(self, range: Range<usize>, replacement: &str) -> Self {
        assert_ne!(range, self.at, "`not_safe` is for the anchor");
        Self {
            over: Some(range),
            ..self.not_safe(replacement)
        }
    }

    /// The same diagnostic, with the edit that its error has in `input`, whatever that writes: [`check`] asserts
    /// that the edit mends the error, and what it writes is for the agreed examples of `programs/mistakes`.
    pub(crate) fn with_its_edit(self, entry: Entry, input: &str) -> Self {
        let is_it = |found: &Self| found.code == self.code && found.at == self.at;
        match check(entry, input).found.into_iter().find(is_it) {
            Some(found) => Self {
                safe: found.safe,
                not_safe: found.not_safe,
                over: found.over,
                ..self
            },
            None => self,
        }
    }

    /// The same diagnostic with no edit, to compare the errors of two texts whose edits differ.
    pub(crate) fn without_its_edit(self) -> Self {
        Self {
            safe: None,
            not_safe: None,
            over: None,
            ..self
        }
    }

    /// Where it is, and the text there.
    pub(crate) fn place(&self) -> String {
        format!("{}..{} {:?}", self.at.start, self.at.end, self.text)
    }

    /// What `laros fix` writes for it, on a line of its own. Nothing where it has no edit.
    pub(crate) fn edit(&self) -> String {
        let mut line = String::new();
        if let Some(safe) = &self.safe {
            line.push_str(&format!("\n    safe: {safe:?}"));
        }
        if let Some(not_safe) = &self.not_safe {
            line.push_str(&format!("\n    not safe: {not_safe:?}"));
        }
        if let Some(over) = &self.over {
            line.push_str(&format!(" over {}..{}", over.start, over.end));
        }
        line
    }

    /// What `laros fix` writes for it, safe or not.
    pub(crate) fn written(&self) -> Option<&str> {
        self.safe.as_deref().or(self.not_safe.as_deref())
    }
}

/// The byte range of the `nth` (from 0) occurrence of `needle` in `input`.
pub(crate) fn at(input: &str, needle: &str, nth: usize) -> Range<usize> {
    let start = input
        .match_indices(needle)
        .nth(nth)
        .unwrap_or_else(|| panic!("occurrence {nth} of {needle:?} not found"))
        .0;
    start..start + needle.len()
}

/// The empty place right behind the `nth` (from 0) occurrence of `needle` in `input`, where something is
/// missing.
pub(crate) fn behind(input: &str, needle: &str, nth: usize) -> Range<usize> {
    let end = at(input, needle, nth).end;
    end..end
}

/// The place at `end` of `input`, as an error says where something is missing: after the word or the number
/// that stands before it, after a string, or just "here".
pub(crate) fn place_behind(input: &str, end: usize) -> Arg {
    let before = input[..end].trim_end();
    if before.ends_with('"') {
        return Arg::from(NoteId::AfterThisText);
    }
    let is_part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.');
    let word = before.rsplit(|c| !is_part(c)).next().unwrap_or_default();
    let is_number = word.starts_with(|c: char| c.is_ascii_digit());
    let word = if is_number {
        word
    } else {
        word.rsplit('.').next().unwrap_or_default()
    };
    if word.is_empty() {
        Arg::from(NoteId::Here)
    } else {
        NoteId::AfterWord.with([word])
    }
}
