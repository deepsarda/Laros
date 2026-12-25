//! The properties every input must keep, checked without recursion so they hold on trees of
//! any depth.

use std::ops::Range;

use laros_base::{FilePath, TextRange, TextSize};
use laros_diagnostics::{Anchor, Code, Diagnostic, LineMap, one_per_line};
use laros_syntax::{
    Mode, Parse, SyntaxKind, SyntaxNode, lex, parse_body_snippet, parse_config_snippet,
    parse_content_snippet, parse_file, parse_match_arms_snippet, validate,
};
use laros_test_support::fuzz::{Exercised, Failure, Input, in_time};

use crate::attribute_advice::{advised, check_attribute_advice};
use crate::printed::Printer;
use crate::silent::check_not_silent;

/// The parser entries a text's label names.
pub(crate) const ENTRIES: [&str; 5] = ["file", "body", "content", "config", "match arms"];

const MODES: [Mode; 8] = [
    Mode::Code,
    Mode::Tag,
    Mode::AttrText,
    Mode::Content,
    Mode::StringSingle,
    Mode::StringMulti,
    Mode::Css,
    Mode::DesignToken,
];

pub(crate) fn file() -> FilePath {
    FilePath::new("lib/random.lr").expect("a valid path")
}

pub(crate) fn parse(entry: &str, file: &FilePath, text: &str) -> Parse {
    in_time(entry, text, || match entry {
        "file" => parse_file(file, text),
        "body" => parse_body_snippet(file, text),
        "content" => parse_content_snippet(file, text),
        "config" => parse_config_snippet(file, text),
        "match arms" => parse_match_arms_snippet(file, text),
        other => panic!("no parser entry is labeled {other:?}"),
    })
}

/// The entry a text labeled `label` goes through, as [`ENTRIES`] writes it.
pub(crate) fn entry_named(label: &str) -> &'static str {
    let known = ENTRIES.iter().find(|entry| **entry == label);
    known.unwrap_or_else(|| panic!("no parser entry is labeled {label:?}"))
}

/// The parse of `text`, read through `entry`, and every error of it: the parser's, then those of its
/// structure.
pub(crate) fn errors_of(entry: &str, text: &str) -> (Parse, Vec<Diagnostic>) {
    let file = file();
    let parsed = parse(entry, &file, text);
    let mut errors = parsed.errors().to_vec();
    errors.extend(validate(&file, &parsed.syntax()));
    (parsed, errors)
}

/// The errors of `text` that people see, of all that were `found` in it.
pub(crate) fn shown(found: &[Diagnostic], text: &str) -> Vec<Diagnostic> {
    let range = |error: &Diagnostic| error.anchor.direct_range();
    one_per_line(found.to_vec(), range, &LineMap::new(text))
}

/// The code, the message and the range of every one of [`errors_of`] `text`.
pub(crate) fn errors_in_place(entry: &str, text: &str) -> Vec<(Code, String, Range<usize>)> {
    let (parsed, errors) = errors_of(entry, text);
    let printer = Printer::new(&parsed, text);
    errors
        .iter()
        .map(|error| {
            let message = printer.message(error);
            let range = error.anchor.direct_range();
            let range = range.expect("a syntax error is anchored at text").into();
            (error.code(), message, range)
        })
        .collect()
}

/// Checks every property on each text of `input`, through the entry its label names, and
/// lexes it alone in every mode.
pub(crate) fn check_input(input: &Input) -> Result<Exercised, Failure> {
    let mut exercised = Vec::new();
    for (entry, text) in &input.files {
        check_parse(entry, text)?;
        check_lexing(text)?;
        exercised.push(entry_named(entry));
    }
    Ok(exercised)
}

/// Checks every property of the parse of `text`, read through `entry`.
pub(crate) fn check_parse(entry: &str, text: &str) -> Result<(), Failure> {
    let file = file();
    let parsed = parse(entry, &file, text);
    let root = parsed.syntax();
    let len = TextSize::try_from(text.len()).expect("fits in u32");
    if root.text_range() != TextRange::new(0.into(), len) {
        return Err(Failure::new(
            "lossless",
            "the root doesn't span the input",
            format!("root at {:?}, input of {len:?} bytes", root.text_range()),
        ));
    }
    if root.text() != text {
        return Err(Failure::new(
            "lossless",
            "the tree's text isn't the input",
            format!("tree text {:?}", root.text().to_string()),
        ));
    }
    check_tokens(&root, text)?;
    check_nodes(&root)?;

    let mut errors = parsed.errors().to_vec();
    errors.extend(validate(&file, &root));
    let printer = Printer::new(&parsed, text);
    for error in &errors {
        check_anchors(error, &file, text)?;
        let _ = (printer.message(error), printer.fix(error));
        if let Some(attribute) = advised(error, &printer) {
            check_attribute_advice(&attribute)?;
        }
    }
    check_not_silent(entry, &root, &errors)?;
    check_shown(&errors, text)?;

    let again = parse(entry, &file, text);
    if again != parsed || validate(&file, &again.syntax()) != errors[parsed.errors().len()..] {
        return Err(Failure::new(
            "deterministic",
            "a second parse differs",
            format!(
                "first errors {:?}\nsecond errors {:?}",
                parsed.errors(),
                again.errors()
            ),
        ));
    }
    Ok(())
}

/// Of all that was `found` in `text`, people see something, and each line that has an error of its own
/// shows one: one that repeats no other, and stands in the text of none. No line shows two.
fn check_shown(found: &[Diagnostic], text: &str) -> Result<(), Failure> {
    let range = |error: &Diagnostic| error.anchor.direct_range();
    let lines = LineMap::new(text);
    let line = |error: &Diagnostic| range(error).map(|at| lines.to_code_point_1based(at.start()).0);
    let shown: Vec<_> = shown(found, text).iter().map(line).collect();
    if !shown.is_sorted_by(|above, below| above < below) {
        return Err(Failure::new(
            "a line shows one error, and they stand in the order of their lines",
            format!("errors on the lines {shown:?}"),
            format!("{found:?}"),
        ));
    }
    let is_in_another = |error: &Diagnostic| {
        found.iter().any(|other| {
            let (Some(at), Some(around)) = (range(error), range(other)) else {
                return false;
            };
            !other.repeats && at != around && around.contains_range(at)
        })
    };
    let lost = found.iter().find(|error| {
        shown.is_empty() || !(error.repeats || shown.contains(&line(error)) || is_in_another(error))
    });
    lost.map_or(Ok(()), |error| {
        Err(Failure::new(
            "each line with a mistake shows one",
            format!("{:?} is lost", error.code()),
            format!("{error:?}, of {found:?}"),
        ))
    })
}

/// The tokens cover the input end to end, in order, and no node but the root starts or ends
/// with trivia (Compiler → 10. The front end → The parser → Its method: trivia is written just
/// before the token it came with).
fn check_tokens(root: &SyntaxNode, text: &str) -> Result<(), Failure> {
    let mut next = TextSize::from(0);
    for token in root
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
    {
        let range = token.text_range();
        if range.start() != next {
            return Err(Failure::new(
                "ranges in bounds",
                format!("token {:?} leaves a gap or overlaps", token.kind()),
                format!(
                    "{:?} at {range:?}, the token before ends at {next:?}",
                    token.kind()
                ),
            ));
        }
        next = range.end();
        if !token.kind().is_trivia() {
            continue;
        }
        let edges = [
            ("starts", token.prev_sibling_or_token().is_none()),
            ("ends", token.next_sibling_or_token().is_none()),
        ];
        for (edge, is_edge) in edges {
            if let Some(parent) = token.parent()
                && is_edge
                && parent.parent().is_some()
            {
                return Err(Failure::new(
                    "trivia is never a node's edge",
                    format!("{:?} {edge} with {:?}", parent.kind(), token.kind()),
                    format!("{:?} at {:?}", parent.kind(), parent.text_range()),
                ));
            }
        }
    }
    if usize::from(next) == text.len() {
        Ok(())
    } else {
        Err(Failure::new(
            "ranges in bounds",
            "the tokens stop before the input's end",
            format!("the last token ends at {next:?} of {}", text.len()),
        ))
    }
}

/// No node but the root is empty, except the `CONTENT` of an element with nothing between its
/// tags: a piece that isn't written gets no node.
fn check_nodes(root: &SyntaxNode) -> Result<(), Failure> {
    for node in root.descendants().skip(1) {
        if node.text_range().is_empty() && node.kind() != SyntaxKind::CONTENT {
            return Err(Failure::new(
                "no empty node",
                format!("an empty {:?} node", node.kind()),
                format!("{:?} at {:?}", node.kind(), node.text_range()),
            ));
        }
    }
    Ok(())
}

/// A syntax error's anchor is a range of `file`, and it and every anchor its quotes and edit
/// name lie inside `text` on character boundaries.
fn check_anchors(error: &Diagnostic, file: &FilePath, text: &str) -> Result<(), Failure> {
    if !matches!(&error.anchor, Anchor::Syntax { file: at, .. } if at == file) {
        return Err(Failure::new(
            "ranges in bounds",
            format!("{:?} isn't anchored at the text of its file", error.code()),
            format!("{:?}", error.anchor),
        ));
    }
    let mut error = error.clone();
    let code = error.code();
    for anchor in error.anchors_mut() {
        let Some(range) = anchor.direct_range() else {
            continue;
        };
        if let Some(what) = range_fault(range, text) {
            return Err(Failure::new(
                "ranges in bounds",
                format!("{code:?} has a range that {what}"),
                format!("{code:?} at {range:?} in {} bytes: {anchor:?}", text.len()),
            ));
        }
    }
    Ok(())
}

/// What's wrong with `range` as a range of `text`, if anything.
pub(crate) fn range_fault(range: TextRange, text: &str) -> Option<&'static str> {
    let (start, end) = (usize::from(range.start()), usize::from(range.end()));
    if end > text.len() {
        Some("ends past the input")
    } else if !text.is_char_boundary(start) || !text.is_char_boundary(end) {
        Some("splits a character")
    } else {
        None
    }
}

/// Each mode, run alone over the whole input, makes progress: every token but `EOF` takes a
/// byte or more, every token and piece of trivia ends inside the input on a character
/// boundary, `EOF` takes none, and every error lies inside the input on character boundaries.
/// A mode stops with `EOF` where its text ends (a line break in a string, a tag's `<` in
/// content), so lexing goes on one character past each stop, until the input's end.
fn check_lexing(text: &str) -> Result<(), Failure> {
    let file = file();
    for mode in MODES {
        let mut offset = 0usize;
        while offset <= text.len() {
            let at = TextSize::try_from(offset).expect("fits in u32");
            let lexed = lex(&file, mode, text, at);
            for error in &lexed.errors {
                check_anchors(error, &file, text).map_err(|f| Failure {
                    detail: format!("lexing in {mode:?} at {offset}: {}", f.detail),
                    ..f
                })?;
            }
            let fault = |what: &str| {
                Failure::new(
                    "every lexer mode makes progress",
                    format!("{mode:?}: {what}"),
                    format!("at byte {offset} of {}: {lexed:?}", text.len()),
                )
            };
            let mut end = offset;
            for len in lexed.trivia.iter().map(|piece| piece.len) {
                end += usize::from(len);
                if end > text.len() || !text.is_char_boundary(end) {
                    return Err(fault(
                        "trivia that ends inside a character or past the input",
                    ));
                }
            }
            end += usize::from(lexed.token.len);
            if end > text.len() || !text.is_char_boundary(end) {
                return Err(fault(
                    "a token that ends inside a character or past the input",
                ));
            }
            if lexed.token.kind == SyntaxKind::EOF {
                if lexed.token.len != 0.into() {
                    return Err(fault("an EOF that takes bytes"));
                }
                // Past the stop, by one character.
                end += text[end..].chars().next().map_or(1, char::len_utf8);
            } else if lexed.token.len == 0.into() {
                return Err(fault("a token of no bytes"));
            }
            offset = end;
        }
    }
    Ok(())
}
