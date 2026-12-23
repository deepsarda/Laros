//! Checking one example: parsing it under its entry, running the validation pass over it, and
//! comparing the errors with its marks and with the messages printed after it.
//!
//! The spec's rule (Language specification → How to read this specification → Marks and
//! examples): every block of Laros code is parsed against the productions, and **a block must
//! parse unless it carries the `syntax error` mark**. What each mark expects is in Compiler →
//! 19. The tools built on the compiler → The compiler's own tests → The document, as tests:
//!
//! - A line marked `<!-- syntax error` has **exactly one** syntax error, and no other line has
//!   one. A line marked `<!-- error` or `<!-- warning` is valid syntax, so a syntax error there
//!   is unexpected too.
//! - A line marked `<!-- error` has an error that isn't a syntax error. The validation pass
//!   finds some of them ([`crate::structure`]), and an error of its own on any other line is
//!   unexpected. The rest need names and types, so they're counted as unchecked, as every
//!   `<!-- warning` is.
//!
//! **Text beside the markup of a content fragment is refused.** A content fragment starts with
//! an `@` statement, and whatever follows it at its own level is text to the language, so a
//! broken statement written there would parse. The document writes text only inside a tag or a
//! block, so text here is code in the wrong fence.
//!
//! **Later features.** Version 1 refuses a feature that ships later with one error, `S035`. An
//! example under a heading marked *(later)* may give it, on any line, and no other error. It
//! never stands for the error of a marked line, which is a mistake in the feature's own design.
//! The parser skips the refused block unread, so what it holds is counted as unchecked.
//!
//! **Placeholders.** `...` and `…` stand for code left out in every example, a whole file
//! included: each of the parser's entries for examples reads them so.

use laros_base::FilePath;
use laros_diagnostics::{Code, Diagnostic};
use laros_docs::{DocExample, Entry, choose_entry};
use laros_syntax::{
    Parse, SyntaxElement, SyntaxKind, SyntaxNode, parse_body_snippet, parse_config_snippet,
    parse_content_snippet, parse_example_file, parse_match_arms_snippet,
};

use crate::comment_marks::read_marks;
use crate::messages::{MessageCheck, compare_with_fence, printed_message};
use crate::structure::structure_errors;

/// One error the parser or the validation pass gave an example.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SyntaxFinding {
    /// Its code, like `S017`.
    pub(crate) code: &'static str,
    /// Its byte range in the example's text; `None` for an anchor that holds no range.
    pub(crate) range: Option<(usize, usize)>,
    /// The 1-based line of the example its range starts on; `None` with no range.
    pub(crate) line: Option<usize>,
    /// Its message, its quotes printed from the example's tree.
    pub(crate) message: String,
}

/// An error, and the message the terminal prints for it, its code and its path left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reported {
    pub(crate) finding: SyntaxFinding,
    pub(crate) printed: String,
}

impl Reported {
    /// `diagnostic`, an error of `parse`, whose text is `text`.
    pub(crate) fn new(parse: &Parse, text: &str, diagnostic: &Diagnostic) -> Self {
        let range = diagnostic
            .anchor
            .direct_range()
            .map(|range| (usize::from(range.start()), usize::from(range.end())));
        Self {
            finding: SyntaxFinding {
                code: diagnostic.code.as_str(),
                range,
                line: range.map(|(start, _)| line_of(text, start)),
                message: diagnostic.code.message_in(&diagnostic.args, parse),
            },
            printed: printed_message(diagnostic, parse),
        }
    }
}

/// How one example's errors compare with its marks and its messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExampleCheck {
    /// The entry it was parsed under.
    pub(crate) entry: Entry,
    /// The errors no mark stands for, in text order: a syntax error on a line not marked
    /// `<!-- syntax error`, each one after the first on a line that is, and an error of the
    /// validation pass on a line not marked `<!-- error`.
    pub(crate) unexpected: Vec<SyntaxFinding>,
    /// The 1-based lines marked `<!-- syntax error` on which no syntax error starts.
    pub(crate) unmet_marks: Vec<usize>,
    /// The 1-based lines of a content fragment's own level where text stands.
    pub(crate) loose_text: Vec<usize>,
    /// How the messages printed after the example compare with its errors'.
    pub(crate) messages: MessageCheck,
    /// How many lines marked `<!-- syntax error` have their syntax error.
    pub(crate) expected: usize,
    /// How many lines marked `<!-- error` have an error of the validation pass.
    pub(crate) validated: usize,
    /// How many lines marked `<!-- error` or `<!-- warning` have none, so what they expect is
    /// for checks that need names and types.
    pub(crate) unchecked_marks: usize,
    /// How many `S035`s a later feature's example gave, each one allowed.
    pub(crate) later: usize,
}

impl ExampleCheck {
    /// Whether the example parses as the document marks it.
    pub(crate) fn passed(&self) -> bool {
        self.unexpected.is_empty()
            && self.unmet_marks.is_empty()
            && self.loose_text.is_empty()
            && !matches!(self.messages, MessageCheck::Differ { .. })
    }
}

/// Parses `example` under the entry its first code chooses, and compares its errors with its
/// marks and the messages after it, a later feature's `S035`s set aside.
pub(crate) fn check_example(example: &DocExample) -> ExampleCheck {
    let code = example.code.as_str();
    let entry = choose_entry(code);
    let parse = parse_example(entry, code);
    let (later, syntax): (Vec<Reported>, Vec<Reported>) = syntax_errors(&parse, code)
        .into_iter()
        .partition(|error| example.is_later() && error.finding.code == Code::S035.as_str());
    let structure = structure_errors(entry, code, &parse);
    // "On a token it can't use, it reports one error" (Compiler → 10. The front end → The parser →
    // Recovery, rule 1), so an example with an error node never passes as one without an error.
    let holds_an_error_node = parse
        .syntax()
        .descendants()
        .any(|node| node.kind() == SyntaxKind::ERROR);
    assert!(
        !holds_an_error_node || !parse.errors().is_empty(),
        "an error node and no error in {code:?}"
    );
    let marks = read_marks(&parse.syntax(), code, &findings(&syntax));

    let (mut unexpected, unmet_marks) =
        compare_with_marks(&marks.syntax_errors, &findings(&syntax));
    let expected = syntax.len() - unexpected.len();
    unexpected.extend(findings(&structure).into_iter().filter(|finding| {
        !finding
            .line
            .is_some_and(|line| marks.errors.contains(&line))
    }));
    unexpected.sort_by_key(|finding| finding.range);
    let has_structure_error = |line: &usize| {
        structure
            .iter()
            .any(|error| error.finding.line == Some(*line))
    };
    let validated = marks
        .errors
        .iter()
        .filter(|line| has_structure_error(line))
        .count();
    let unchecked_marks = marks.errors.len() - validated + marks.warnings.len();

    // As the terminal prints them: by where they start, then by code.
    let mut errors = [syntax, structure].concat();
    errors.sort_by_key(|error| (error.finding.range, error.finding.code));
    ExampleCheck {
        entry,
        unexpected,
        unmet_marks,
        loose_text: loose_text(entry, &parse.syntax(), code),
        messages: compare_with_fence(
            example.expected_messages.as_deref(),
            &errors,
            unchecked_marks > 0,
        ),
        expected,
        validated,
        unchecked_marks,
        later: later.len(),
    }
}

/// The syntax errors `code` gives under `entry`, in the parser's order.
pub(crate) fn syntax_findings(entry: Entry, code: &str) -> Vec<SyntaxFinding> {
    findings(&syntax_errors(&parse_example(entry, code), code))
}

/// The path every example is parsed as: the parser reads nothing from it but where its errors
/// are anchored.
pub(crate) fn example_file() -> FilePath {
    FilePath::new("doc_example.lr").expect("a valid relative path")
}

fn parse_example(entry: Entry, code: &str) -> Parse {
    let file = example_file();
    match entry {
        Entry::File => parse_example_file(&file, code),
        Entry::Body => parse_body_snippet(&file, code),
        Entry::MatchArms => parse_match_arms_snippet(&file, code),
        Entry::Content => parse_content_snippet(&file, code),
        Entry::ConfigEntries => parse_config_snippet(&file, code),
    }
}

/// The syntax errors of `parse`, whose text is `code`, in the parser's order.
fn syntax_errors(parse: &Parse, code: &str) -> Vec<Reported> {
    parse
        .errors()
        .iter()
        .map(|diagnostic| Reported::new(parse, code, diagnostic))
        .collect()
}

fn findings(errors: &[Reported]) -> Vec<SyntaxFinding> {
    errors.iter().map(|error| error.finding.clone()).collect()
}

/// The 1-based line of `text` that byte `offset` stands on.
pub(crate) fn line_of(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    1 + text.as_bytes()[..end]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
}

/// Compares `findings` with the lines `marked` with `<!-- syntax error`, each of which stands
/// for one: the findings no mark stands for, which are the ones on an unmarked line and every
/// one but the first on a marked line, and the marked lines on which none starts. A finding with
/// no line is never on a marked one.
pub(crate) fn compare_with_marks(
    marked: &[usize],
    findings: &[SyntaxFinding],
) -> (Vec<SyntaxFinding>, Vec<usize>) {
    let mut unmet: Vec<usize> = marked.to_vec();
    unmet.sort_unstable();
    unmet.dedup();
    let mut unexpected = Vec::new();
    for finding in findings {
        match unmet.iter().position(|&line| finding.line == Some(line)) {
            Some(met) => {
                unmet.remove(met);
            }
            None => unexpected.push(finding.clone()),
        }
    }
    (unexpected, unmet)
}

/// The 1-based lines where text stands at the own level of `code`, a content fragment, outside
/// every tag, `@` statement, insertion and comment. None in any other fragment, where text is a
/// syntax error.
fn loose_text(entry: Entry, root: &SyntaxNode, code: &str) -> Vec<usize> {
    if entry != Entry::Content {
        return Vec::new();
    }
    let mut lines: Vec<usize> = root
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .filter(|token| !token.kind().is_trivia() && token.kind() != SyntaxKind::PLACEHOLDER)
        .filter_map(|token| {
            let text = token.text();
            let blank = text.len() - text.trim_start().len();
            let start = usize::from(token.text_range().start());
            (blank < text.len()).then(|| line_of(code, start + blank))
        })
        .collect();
    lines.dedup();
    lines
}
