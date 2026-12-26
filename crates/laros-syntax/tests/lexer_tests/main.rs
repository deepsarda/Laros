//! Exhaustive full-stream lexer tests covering all 7 Laros lexer modes,
//! mode transitions, trivia, `break_before`, lossless round-trip, contiguous
//! coverage, and exact lexer diagnostics.

mod code;
mod css_escapes;
mod css_tokens;
mod ends_of_comments;
mod ends_of_files;
mod markup;
mod strings;
mod value_signs;

use std::ops::Range;

use laros_base::{FilePath, TextRange, TextSize};
use laros_diagnostics::words::Place;
use laros_diagnostics::{Anchor, Change, Code, Diagnostic, Message, NoSource};
use laros_syntax::{Mode, SyntaxKind, TextSource, lex};
use laros_test_support::{
    assert_contiguous_coverage, assert_lossless_round_trip, assert_span_in_bounds,
};

/// The file every lexer test's text is, where its errors are anchored.
pub(crate) fn test_file() -> FilePath {
    FilePath::new("test.lr").expect("a valid path")
}

/// The text range a lexer error is anchored at.
pub(crate) fn error_range(error: &Diagnostic) -> TextRange {
    error
        .anchor
        .direct_range()
        .expect("a lexer error is anchored at its text")
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct StreamItem<'a> {
    pub(crate) is_trivia: bool,
    pub(crate) kind: SyntaxKind,
    pub(crate) text: &'a str,
    pub(crate) break_before: bool,
}

/// Runs `lex(mode, input, offset)` until `EOF`, asserting lossless round-trip,
/// contiguous byte coverage, and valid UTF-8 diagnostic spans on every input. Each token's
/// `break_before` has to say what the trivia before it does, the one at the file's end too, whose
/// place among the items is the list's end.
pub(crate) fn lex_all_in_mode(mode: Mode, input: &str) -> (Vec<StreamItem<'_>>, Vec<Diagnostic>) {
    let file = test_file();
    let mut items = Vec::new();
    let mut errors = Vec::new();
    let mut lengths = Vec::new();
    let mut reconstructed = String::with_capacity(input.len());
    let mut offset = 0usize;

    loop {
        let lexed = lex(&file, mode, input, TextSize::try_from(offset).unwrap());
        let step_start = offset;

        for piece in &lexed.trivia {
            let len = usize::from(piece.len);
            let slice = &input[offset..offset + len];
            items.push(StreamItem {
                is_trivia: true,
                kind: piece.kind,
                text: slice,
                break_before: false,
            });
            reconstructed.push_str(slice);
            lengths.push(len);
            offset += len;
        }

        for err in &lexed.errors {
            let range = error_range(err);
            assert_eq!(err.anchor.file(), Some(&file));
            assert_span_in_bounds(input, usize::from(range.start()), usize::from(range.end()));
            errors.push(err.clone());
        }

        let trivia = &input[step_start..offset];
        assert_eq!(
            lexed.token.break_before,
            trivia.contains('\n'),
            "`break_before` after {trivia:?}, before {:?}",
            lexed.token.kind
        );

        if lexed.token.kind == SyntaxKind::EOF {
            assert_eq!(usize::from(lexed.token.len), 0);
            assert_eq!(
                usize::from(lexed.total_len()),
                offset - step_start,
                "Lexed::total_len mismatch at EOF"
            );
            break;
        }

        let tok_len = usize::from(lexed.token.len);
        assert!(tok_len > 0, "non-EOF token must consume at least 1 byte");
        let slice = &input[offset..offset + tok_len];
        items.push(StreamItem {
            is_trivia: false,
            kind: lexed.token.kind,
            text: slice,
            break_before: lexed.token.break_before,
        });
        reconstructed.push_str(slice);
        lengths.push(tok_len);
        offset += tok_len;
        assert_eq!(
            usize::from(lexed.total_len()),
            offset - step_start,
            "Lexed::total_len mismatch"
        );
    }

    assert_lossless_round_trip(input, &reconstructed);
    assert_contiguous_coverage(input, lengths);
    (items, errors)
}

pub(crate) fn tok(kind: SyntaxKind, text: &str, break_before: bool) -> StreamItem<'_> {
    StreamItem {
        is_trivia: false,
        kind,
        text,
        break_before,
    }
}

pub(crate) fn triv(kind: SyntaxKind, text: &str) -> StreamItem<'_> {
    StreamItem {
        is_trivia: true,
        kind,
        text,
        break_before: false,
    }
}

/// One lexer error, with everything a person sees: the code, the exact span and its text,
/// the rendered message and fix line, and the replacement `laros fix` would write.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct LexDiag {
    pub(crate) code: Code,
    pub(crate) at: Range<usize>,
    pub(crate) text: String,
    pub(crate) message: String,
    pub(crate) fix: String,
    /// What `laros fix` writes, where that can't change what the code does.
    pub(crate) safe: Option<String>,
    /// The replacement, where it isn't safe.
    pub(crate) not_safe: Option<String>,
    /// The bytes that the replacement takes the place of, where they aren't the anchor's.
    pub(crate) over: Option<Range<usize>>,
}

impl LexDiag {
    pub(crate) fn safe(mut self, replacement: &str) -> Self {
        self.safe = Some(replacement.to_owned());
        self
    }

    /// [`Self::safe`], with the replacement over `range`, which isn't the anchor.
    pub(crate) fn safe_over(self, range: Range<usize>, replacement: &str) -> Self {
        assert_ne!(range, self.at, "`safe` is for the anchor");
        Self {
            over: Some(range),
            ..self.safe(replacement)
        }
    }

    pub(crate) fn not_safe(mut self, replacement: &str) -> Self {
        self.not_safe = Some(replacement.to_owned());
        self
    }
}

/// The error of an operator that Laros doesn't have, as the table of words says it. What each row says is
/// written out in the snapshot of all rows (`word_table`).
pub(crate) fn of_word(word: &str, place: Place, at: Range<usize>) -> LexDiag {
    let error = Diagnostic::of_known_word(word, place, Anchor::File(test_file()));
    ldiag(error.message, at, word)
}

/// The error of `comment`, written at byte `start` as another language writes one. Its sign is marked.
pub(crate) fn refused_comment(start: usize, comment: &str) -> LexDiag {
    let sign = if comment.starts_with('#') {
        "#"
    } else {
        &comment[.."//".len()]
    };
    of_word(sign, Place::Comment, start..start + sign.len())
}

/// [`refused_comment`], for one that `laros fix` writes as `right`.
pub(crate) fn mended_comment(start: usize, comment: &str, right: &str) -> LexDiag {
    let error = refused_comment(start, comment);
    let whole = start..start + comment.len();
    if whole == error.at {
        error.safe(right)
    } else {
        error.safe_over(whole, right)
    }
}

/// An expected lexer error with no edit, which says `message`. It has the message's own words, and what the words stand
/// in is written out once, in `all_messages` of `laros-diagnostics`.
pub(crate) fn ldiag(message: impl Into<Message>, at: Range<usize>, text: &str) -> LexDiag {
    let message = message.into();
    let (code, says, help) = (
        message.code(),
        message.text(&NoSource),
        message.help(&NoSource),
    );
    ldiag_in_full(code, at, text, &says, &help)
}

/// An expected lexer error with no edit, with its sentences as a test writes them.
pub(crate) fn ldiag_in_full(
    code: Code,
    at: Range<usize>,
    text: &str,
    message: &str,
    fix: &str,
) -> LexDiag {
    LexDiag {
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

/// The byte range of the `nth` (0-based) occurrence of `needle` in `input`.
pub(crate) fn at(input: &str, needle: &str, nth: usize) -> Range<usize> {
    let start = input
        .match_indices(needle)
        .nth(nth)
        .unwrap_or_else(|| panic!("occurrence {nth} of {needle:?} in {input:?}"))
        .0;
    start..start + needle.len()
}

/// Renders every error in full.
pub(crate) fn lex_diags(input: &str, errors: &[Diagnostic]) -> Vec<LexDiag> {
    let file = test_file();
    let source = TextSource::new(&file, input);
    errors
        .iter()
        .map(|e| {
            let range = error_range(e);
            let (start, end) = (usize::from(range.start()), usize::from(range.end()));
            assert_span_in_bounds(input, start, end);
            let (written, over) = replacement(e).unzip();
            let is_safe = e.edit.as_ref().is_some_and(|edit| edit.safe);
            let (safe, not_safe) = if is_safe {
                (written, None)
            } else {
                (None, written)
            };
            LexDiag {
                code: e.code(),
                at: start..end,
                text: input[start..end].to_owned(),
                message: e.message.text(&source),
                fix: e.message.help(&source),
                safe,
                not_safe,
                over: over.flatten(),
            }
        })
        .collect()
}

/// The text that `laros fix` writes for an error that has an edit, and the bytes it takes the place of where
/// they aren't the error's own. An edit is one replacement: a test has no way to expect another one, so none
/// goes unseen.
fn replacement(error: &Diagnostic) -> Option<(String, Option<Range<usize>>)> {
    let edit = error.edit.as_ref()?;
    let [
        Change::Text {
            at,
            place: laros_diagnostics::Place::Replace,
            text,
        },
    ] = &edit.changes[..]
    else {
        panic!("{:?}'s edit is not one replacement", error.code())
    };
    let range = at.direct_range().expect("an edit of the text itself");
    let range = usize::from(range.start())..usize::from(range.end());
    Some((text.clone(), (*at != error.anchor).then_some(range)))
}
