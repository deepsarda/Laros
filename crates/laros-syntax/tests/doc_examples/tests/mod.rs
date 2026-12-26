//! Tests of the check itself: what it finds in an example of its own, so that a pass of the
//! document's examples means what it says.

mod broken_fragments;
mod messages;
mod placement;
mod swallowed_marks;
mod verdict;

use laros_diagnostics::{
    Message, NoSource, NoteId,
    messages::{S006, S017},
};
use laros_docs::{DocExample, Entry, ExtractionResult, extract_from_markdown};

use crate::check::{ExampleCheck, SyntaxFinding};
use crate::messages::MessageCheck;

fn extracted(markdown: &str) -> ExtractionResult {
    extract_from_markdown(markdown, &[]).expect("valid markdown")
}

/// The one example a fence holding `code` gives.
pub(crate) fn example(code: &str) -> DocExample {
    example_under("", code)
}

/// The one example a fence holding `code` gives under `headings`.
pub(crate) fn example_under(headings: &str, code: &str) -> DocExample {
    only_example(&format!("{headings}\n```\n{code}\n```\n"))
}

/// The one example a fence holding `code` gives with a fence of messages, `messages`, after it.
fn example_with_messages(code: &str, messages: &str) -> DocExample {
    let example = only_example(&format!("```\n{code}\n```\n\n```\n{messages}\n```\n"));
    assert_eq!(example.expected_messages.as_deref(), Some(messages));
    example
}

fn only_example(markdown: &str) -> DocExample {
    let mut extracted = extracted(markdown);
    assert_eq!(extracted.examples.len(), 1, "one fence, one example");
    extracted.examples.remove(0)
}

/// The check of an example that parses under `entry` with no error, no mark and no messages.
pub(crate) fn clean(entry: Entry) -> ExampleCheck {
    ExampleCheck {
        entry,
        unexpected: vec![],
        unmet_marks: vec![],
        loose_text: vec![],
        messages: MessageCheck::NoFence,
        expected: 0,
        validated: 0,
        unchecked_marks: 0,
        later: 0,
    }
}

/// The error `message` at the `nth` `written` of `text`.
pub(crate) fn finding(
    text: &str,
    written: &str,
    nth: usize,
    message: impl Into<Message>,
) -> SyntaxFinding {
    let message = message.into();
    let (start, _) = text
        .match_indices(written)
        .nth(nth)
        .unwrap_or_else(|| panic!("{written} in {text}"));
    SyntaxFinding {
        code: message.code().as_str(),
        range: Some((start, start + written.len())),
        line: Some(1 + text[..start].matches('\n').count()),
        message: message.text(&NoSource),
    }
}

/// `S006` at the single-quoted string `written`, the only one of `text`.
fn single_quotes(text: &str, written: &str) -> SyntaxFinding {
    let message = S006 {
        found: written,
        words: NoteId::SingleQuotes,
        right: written.replace('\'', "\""),
    };
    finding(text, written, 0, message)
}

/// `S017` at the `-` of `- discount`, which starts a line of `text`. The fix isn't part of what it says.
pub(crate) fn starts_with_a_minus(text: &str) -> SyntaxFinding {
    let mut finding = finding(text, "- discount", 0, S017::BelowAStatement {});
    finding.range = finding.range.map(|(start, _)| (start, start + 1));
    finding
}
