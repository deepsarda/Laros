//! Full-tree CST parser tests.
//!
//! Every test goes through [`check`], which asserts the structural invariants on the whole
//! tree (lossless round-trip, tokens covering the input end to end, no non-root node starting
//! or ending with trivia, no non-root node of zero width but an empty element's `CONTENT`, no
//! error node without an error,
//! every diagnostic span in bounds) and returns the complete diagnostic
//! list with each error's rendered message, fix line and safe replacement. The trees of correct
//! code, and one for each way the parser recovers, are asserted whole, through a snapshot of the
//! complete CST, or, for inputs too large to print, through exact node counts.

mod around;
mod correct_code_over_lines;
mod correct_holes;
mod declarations;
mod design_doc_snapshots;
mod edits;
mod elements_in_the_messages;
mod expressions;
mod import_names;
mod long_quotes;
mod markup;
mod missing_pieces;
mod nesting;
mod placeholders;
mod reads_as;
mod recovery;
mod reserved_keywords;
mod source_files;
mod statements;
mod table_rows;
mod type_errors;
mod value_signs;
mod values_in_text;

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::{Mutex, PoisonError};

use laros_base::FilePath;
use laros_diagnostics::{
    Anchor, Arg, Change, Code, Diagnostic, LineMap, Message, MessageLine, NoSource, NoteId, Place,
    messages::S007, one_per_line, words,
};
use laros_syntax::{
    Parse, SyntaxKind, SyntaxNode, parse_body_snippet, parse_config_snippet, parse_content_snippet,
    parse_example_file, parse_file, parse_match_arms_snippet, validate,
};
use laros_test_support::{
    assert_lossless_round_trip, assert_span_in_bounds, format_compiler_snapshot,
};

use crate::edits::assert_edits_mend;

/// Which parser entry point a test input goes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Entry {
    File,
    /// A whole file whose name ends in `.server.lr`, so its declarations may have an `export`.
    ServerFile,
    /// A whole file of the design document, where `...` and `…` stand for code left out.
    Example,
    Body,
    Content,
    Config,
    MatchArms,
}

impl Entry {
    fn parse(self, file: &FilePath, input: &str) -> Parse {
        match self {
            Self::File | Self::ServerFile => parse_file(file, input),
            Self::Example => parse_example_file(file, input),
            Self::Body => parse_body_snippet(file, input),
            Self::Content => parse_content_snippet(file, input),
            Self::Config => parse_config_snippet(file, input),
            Self::MatchArms => parse_match_arms_snippet(file, input),
        }
    }

    /// The file that a text of this kind is, where its errors are anchored.
    fn path(self) -> FilePath {
        if self == Self::ServerFile {
            FilePath::new("test.server.lr").expect("a valid path")
        } else {
            test_file()
        }
    }
}

/// An ordinary file and a server file, with what the advice of each writes before a declaration that
/// TypeScript exports: "only server, client and worker files take `export`" (Language specification →
/// Modules → What a module shares, rule 2).
pub(crate) const EXPORTS: [(Entry, &str); 2] = [(Entry::File, ""), (Entry::ServerFile, "export ")];

/// The file a parser test's text is where its [`Entry`] asks for no other.
pub(crate) fn test_file() -> FilePath {
    FilePath::new("test.lr").expect("a valid path")
}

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
    fn place(&self) -> String {
        format!("{}..{} {:?}", self.at.start, self.at.end, self.text)
    }

    /// What `laros fix` writes for it, on a line of its own. Nothing where it has no edit.
    fn edit(&self) -> String {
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

/// A parse with every invariant checked, and its complete diagnostic list: the parser's
/// errors, then the structural validator's.
pub(crate) struct Checked {
    pub(crate) parse: Parse,
    /// The errors that people see.
    pub(crate) diags: Vec<Diag>,
    /// What each of `diags` says.
    messages: Vec<Message>,
    /// Every error, those that another one on their line hides too.
    pub(crate) found: Vec<Diag>,
}

impl Checked {
    pub(crate) fn root(&self) -> SyntaxNode {
        self.parse.syntax()
    }

    /// The number of nodes of `kind` in the tree.
    pub(crate) fn count(&self, kind: SyntaxKind) -> usize {
        self.root()
            .descendants()
            .filter(|node| node.kind() == kind)
            .count()
    }
}

/// Parses `input` through `entry`, asserts every structural invariant, and that each edit that
/// `laros fix` makes on its own mends its error, and returns the complete diagnostic list.
pub(crate) fn check(entry: Entry, input: &str) -> Checked {
    let checked = check_as_written(entry, input);
    assert_edits_mend(entry, input, &checked.found);
    checked
}

/// [`check`], but for its edits.
fn check_as_written(entry: Entry, input: &str) -> Checked {
    let file = entry.path();
    let parse = entry.parse(&file, input);
    assert_eq!(parse.file(), &file);
    let root = parse.syntax();
    assert_eq!(usize::from(root.text_range().start()), 0);
    assert_eq!(usize::from(root.text_range().end()), input.len());
    assert_lossless_round_trip(input, &root.text().to_string());
    assert_tokens_cover_input(&root, input);
    assert_no_zero_width_nodes(&root);

    let mut errors: Vec<Diagnostic> = parse.errors().to_vec();
    errors.extend(validate(&file, &root));
    let found: Vec<Diag> = errors.iter().map(|e| to_diag(&parse, input, e)).collect();
    let shown = shown(input, errors);
    assert_eq!(
        shown.is_empty(),
        found.is_empty(),
        "{:?}",
        format_diags(&found)
    );
    let diags: Vec<Diag> = shown.iter().map(|e| to_diag(&parse, input, e)).collect();
    assert_no_error_node_is_silent(&root, &diags);
    let messages = shown.into_iter().map(|error| error.message).collect();
    Checked {
        parse,
        diags,
        messages,
        found,
    }
}

/// The errors of `input` that people see, of all that were `found` in it.
fn shown(input: &str, found: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let range = |error: &Diagnostic| error.anchor.direct_range();
    one_per_line(found, range, &LineMap::new(input))
}

/// An error as tests assert it, its quotes printed from the tree `parse`, as every printer does.
fn to_diag(parse: &Parse, input: &str, error: &Diagnostic) -> Diag {
    assert_eq!(error.anchor.file(), Some(parse.file()));
    let range = error
        .anchor
        .direct_range()
        .expect("a syntax error is anchored at its text");
    let (start, end) = (usize::from(range.start()), usize::from(range.end()));
    assert_span_in_bounds(input, start, end);
    long_quotes::assert_has_a_row(error.code(), error.message.args(), parse);
    let (written, over) = replacement(input, error).unzip();
    let is_safe = error.edit.as_ref().is_some_and(|edit| edit.safe);
    let (safe, not_safe) = if is_safe {
        (written, None)
    } else {
        (None, written)
    };
    Diag {
        code: error.code(),
        at: start..end,
        text: input[start..end].to_owned(),
        message: error.message.text(parse),
        fix: error.message.help(parse),
        safe,
        not_safe,
        over: over.filter(|over| *over != (start..end)),
    }
}

/// The text `laros fix` writes for an error, and the bytes it replaces, when it has an edit:
/// replacements in the error's file. Several of them, one behind another, are one from the first to the
/// last, with what stands between them as it was. A test has no way to expect any other edit, so none
/// goes unseen.
fn replacement(input: &str, error: &Diagnostic) -> Option<(String, Range<usize>)> {
    let edit = error.edit.as_ref()?;
    let mut whole: Option<(String, Range<usize>)> = None;
    for change in &edit.changes {
        let Change::Text {
            at,
            place: Place::Replace,
            text,
        } = change
        else {
            panic!("{:?}'s edit is no replacement: {change:?}", error.code())
        };
        assert_eq!(at.file(), error.anchor.file());
        let range = at.direct_range().expect("an edit's text");
        let (start, end) = (usize::from(range.start()), usize::from(range.end()));
        assert_span_in_bounds(input, start, end);
        whole = Some(match whole {
            None => (text.clone(), start..end),
            Some((written, over)) => {
                assert!(over.end <= start, "{:?}'s edits are in order", error.code());
                let between = &input[over.end..start];
                (format!("{written}{between}{text}"), over.start..end)
            }
        });
    }
    assert!(whole.is_some(), "{:?}'s edit changes nothing", error.code());
    whole
}

/// Asserts, in one pass with no recursion (so it runs on trees of any depth), that the tokens
/// cover the input end to end, and that no node but the root starts or ends with trivia
/// (Compiler → 10. The front end → The parser → Its method: trivia is written just before the
/// token it came with).
fn assert_tokens_cover_input(root: &SyntaxNode, input: &str) {
    let mut next = 0usize;
    for element in root.descendants_with_tokens() {
        let Some(token) = element.as_token() else {
            continue;
        };
        let range = token.text_range();
        assert_eq!(
            usize::from(range.start()),
            next,
            "token {:?}@{range:?} leaves a gap or overlaps the token before it",
            token.kind()
        );
        next = usize::from(range.end());
        assert_span_in_bounds(input, usize::from(range.start()), next);
        if !token.kind().is_trivia() {
            continue;
        }
        for (edge, is_edge) in [
            ("starts", token.prev_sibling_or_token().is_none()),
            ("ends", token.next_sibling_or_token().is_none()),
        ] {
            if let Some(parent) = token.parent()
                && is_edge
                && parent.parent().is_some()
            {
                panic!(
                    "inner node {:?}@{:?} {edge} with trivia {:?} {:?}",
                    parent.kind(),
                    parent.text_range(),
                    token.kind(),
                    token.text()
                );
            }
        }
    }
    assert_eq!(next, input.len(), "the tokens stop before the input's end");
}

/// Asserts, with no recursion, that no node but the root is empty, except the `CONTENT` of an
/// element with nothing between its tags. A piece that isn't written gets no node at all, as
/// the parser "writes no node for the right side" of `a +` (Compiler → 10. The front end →
/// The parser → Its method, its second failing case), so an empty node can only be a parser bug.
fn assert_no_zero_width_nodes(root: &SyntaxNode) {
    for node in root.descendants().skip(1) {
        assert!(
            !node.text_range().is_empty() || node.kind() == SyntaxKind::CONTENT,
            "node {:?}@{:?} is empty",
            node.kind(),
            node.text_range()
        );
    }
}

/// Asserts that a tree with an error node comes with an error: the parser "reports one error" where
/// it wraps what it can't use in an error node (Compiler → 10. The front end → The parser → Recovery,
/// rule 1), and a file with no error is compiled.
fn assert_no_error_node_is_silent(root: &SyntaxNode, diags: &[Diag]) {
    let is_error = |node: &SyntaxNode| node.kind() == SyntaxKind::ERROR;
    if diags.is_empty()
        && let Some(node) = root.descendants().find(is_error)
    {
        panic!(
            "no error for the error node {:?} at {:?} in {:?}",
            node.text().to_string(),
            node.text_range(),
            root.text().to_string()
        );
    }
}

/// One line per diagnostic, with its fix and its replacement on the lines below.
pub(crate) fn format_diags(diags: &[Diag]) -> Vec<String> {
    let format = |d: &Diag| {
        let (code, at, edit) = (d.code.as_str(), d.place(), d.edit());
        format!("{code}@{at}: {}\n    fix: {}{edit}", d.message, d.fix)
    };
    diags.iter().map(format).collect()
}

/// [`format_diags`] for a snapshot, which has no sentence of a message: only its name, then each word
/// that fills it in.
fn name_diags(checked: &Checked) -> Vec<String> {
    let of_one = |(diag, message): (&Diag, &Message)| {
        let mut out = format!("{}@{}", message.name(), diag.place());
        for (hole, word) in message.holes() {
            let word = name_word(word, &checked.parse);
            out.push_str(format!("\n    {hole}: {word}").trim_end());
        }
        out + &diag.edit()
    };
    checked
        .diags
        .iter()
        .zip(&checked.messages)
        .map(of_one)
        .collect()
}

/// A word of a message: a note by its name and its own words, anything else as a line of help prints it.
fn name_word(word: &Arg, parse: &Parse) -> String {
    let Arg::Note(note, words) = word else {
        return word.print(parse, MessageLine::Fix);
    };
    let words: Vec<String> = words.iter().map(|word| name_word(word, parse)).collect();
    if words.is_empty() {
        format!("{note:?}")
    } else {
        format!("{note:?}({})", words.join(", "))
    }
}

/// Snapshots the source, the complete CST and the complete diagnostic list of `checked`.
pub(crate) fn assert_snapshot(name: &str, input: &str, checked: &Checked) {
    assert_name_is_free(name, input);
    let snap = format_compiler_snapshot(input, &checked.parse.dump_tree(), &name_diags(checked));
    insta::with_settings!({ snapshot_path => "../snapshots" }, {
        insta::assert_snapshot!(name, snap);
    });
}

/// The only error of `input`, which is on this `line` of it, counted from 1. It's for a test of what stands
/// around a mistake: what the error says there is for the agreed examples of `programs/mistakes`.
#[track_caller]
pub(crate) fn one_error_on(line: usize, entry: Entry, input: &str) -> Diag {
    let diags = check(entry, input).diags;
    let [error] = &diags[..] else {
        panic!("one error, on line {line} of {input:?}: {diags:?}")
    };
    let above = input[..error.at.start].matches('\n').count();
    assert_eq!(above + 1, line, "the line of {error:?} in {input:?}");
    error.clone()
}

/// Checks `input`, and snapshots its tree with its errors, which stand nowhere else.
pub(crate) fn assert_tree(name: &str, entry: Entry, input: &str) -> Checked {
    let checked = check(entry, input);
    assert_snapshot(name, input, &checked);
    checked
}

/// Checks `input`, and asserts its diagnostics are exactly `expected`.
pub(crate) fn assert_errors(entry: Entry, input: &str, expected: &[Diag]) -> Checked {
    let checked = check(entry, input);
    assert_eq!(checked.diags, expected, "diagnostics for {input:?}");
    checked
}

/// Checks `input`, asserts its diagnostics are exactly `expected`, and snapshots its tree.
/// That's for correct code, and once for each way the parser recovers. Other wrong code has [`assert_errors`].
pub(crate) fn assert_parse(name: &str, entry: Entry, input: &str, expected: &[Diag]) -> Checked {
    let checked = assert_errors(entry, input, expected);
    assert_snapshot(name, input, &checked);
    checked
}

/// The input that each snapshot name of this run belongs to.
static SNAPSHOT_NAMES: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// Asserts that no other input has the snapshot `name`: two tests that share one overwrite each
/// other's file, and whichever is accepted last hides what the other one checks.
fn assert_name_is_free(name: &str, input: &str) {
    let first = SNAPSHOT_NAMES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(name.to_owned())
        .or_insert_with(|| input.to_owned())
        .clone();
    assert_eq!(first, input, "two inputs use the snapshot name `{name}`");
}

#[test]
fn one_input_may_use_its_snapshot_name_again() {
    assert_name_is_free("a_name_used_again", "a()\n");
    assert_name_is_free("a_name_used_again", "a()\n");
}

#[test]
#[should_panic(expected = "two inputs use the snapshot name `a_name_used_twice`")]
fn a_second_input_with_a_used_snapshot_name_fails() {
    assert_name_is_free("a_name_used_twice", "a()\n");
    assert_name_is_free("a_name_used_twice", "b()\n");
}
