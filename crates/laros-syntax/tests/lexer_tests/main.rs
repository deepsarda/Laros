//! Exhaustive full-stream lexer tests covering all 7 Laros lexer modes,
//! mode transitions, trivia, `break_before`, lossless round-trip, contiguous
//! coverage, and exact lexer diagnostics.

mod code;
mod css_tokens;
mod markup;
mod strings;

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Code, render_text};
use laros_syntax::{LexError, Mode, SyntaxKind, lex};
use laros_test_support::{
    assert_contiguous_coverage, assert_lossless_round_trip, assert_span_in_bounds,
};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct StreamItem<'a> {
    pub(crate) is_trivia: bool,
    pub(crate) kind: SyntaxKind,
    pub(crate) text: &'a str,
    pub(crate) break_before: bool,
}

/// Runs `lex(mode, input, offset)` until `EOF`, asserting lossless round-trip,
/// contiguous byte coverage, and valid UTF-8 diagnostic spans on every input.
pub(crate) fn lex_all_in_mode(mode: Mode, input: &str) -> (Vec<StreamItem<'_>>, Vec<LexError>) {
    let mut items = Vec::new();
    let mut errors = Vec::new();
    let mut lengths = Vec::new();
    let mut reconstructed = String::with_capacity(input.len());
    let mut offset = 0usize;

    loop {
        let lexed = lex(mode, input, TextSize::try_from(offset).unwrap());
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
            assert_span_in_bounds(
                input,
                usize::from(err.range.start()),
                usize::from(err.range.end()),
            );
            errors.push(err.clone());
        }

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

pub(crate) fn err_details<'a>(
    input: &'a str,
    errors: &'a [LexError],
) -> Vec<(Code, &'a str, TextRange, Option<&'a str>)> {
    errors
        .iter()
        .map(|e| {
            let start = usize::from(e.range.start());
            let end = usize::from(e.range.end());
            assert_span_in_bounds(input, start, end);
            // Ensure error text & fix templates render cleanly with provided args.
            let _ = render_text(e.code.row().text, &e.args);
            let _ = render_text(e.code.row().fix, &e.args);
            (
                e.code,
                &input[start..end],
                e.range,
                e.safe_replacement.as_deref(),
            )
        })
        .collect()
}
