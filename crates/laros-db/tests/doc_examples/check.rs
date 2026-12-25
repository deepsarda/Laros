//! Comparing the errors name lookup gives the whole files with the ones they're meant to have.

use std::fmt;

use laros_db::{DbLocate, front_end_diagnostics, parse};
use laros_diagnostics::{Anchor, Code, Locate};
use laros_docs::ExtractionResult;
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use crate::project::{file_path, project_of};
use crate::whole_files::{Counts, WholeFile, whole_files};

/// Each code an example is meant to have, with the names it stands at, as they're written and
/// with a space between them: `"Cart CartId"`, and a component by its tag's start, `"<Card"`.
type Errors = &'static [(Code, &'static str)];

/// The names one example uses and leaves out, so that name lookup reports each one.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LeftOut {
    /// The path the example names.
    file: &'static str,
    /// The heading it stands under, the innermost one.
    under: &'static str,
    /// Which one it is of the examples of `file` under that heading, from 0.
    nth: usize,
    errors: Errors,
    /// Why the example may leave them out.
    why: &'static str,
}

impl LeftOut {
    /// The names left out by the first example of `file` under the heading `under`.
    pub(crate) const fn of(
        file: &'static str,
        under: &'static str,
        errors: Errors,
        why: &'static str,
    ) -> Self {
        Self {
            file,
            under,
            nth: 0,
            errors,
            why,
        }
    }

    /// The names left out by the second one.
    pub(crate) const fn second(
        file: &'static str,
        under: &'static str,
        errors: Errors,
        why: &'static str,
    ) -> Self {
        Self {
            nth: 1,
            ..Self::of(file, under, errors, why)
        }
    }

    /// What says which example it's of.
    pub(crate) fn key(&self) -> (&'static str, &'static str, usize) {
        (self.file, self.under, self.nth)
    }

    fn is_of(&self, file: &WholeFile<'_>) -> bool {
        self.key() == (file.path, file.under(), file.nth)
    }

    /// Each name it expects an error at, with its code.
    fn names(&self) -> impl Iterator<Item = (Code, &'static str)> {
        self.errors
            .iter()
            .flat_map(|(code, names)| names.split(' ').map(|name| (*code, name)))
    }
}

/// An error that name lookup gave a file.
#[derive(Debug, Clone, PartialEq, Eq)]
struct NameError {
    code: Code,
    /// The text it stands at.
    written: String,
    /// The 1-based line of the example it starts on.
    line: usize,
    message: String,
}

/// What a passing check covered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Summary {
    pub(crate) counts: Counts,
    pub(crate) whole_files: usize,
    /// How many whole files have no error at all.
    clean: usize,
    /// How many errors stand at a name of the list.
    left_out: usize,
    /// How many errors stand on a line the document marks as one that doesn't compile.
    marked: usize,
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "names looked up in {} whole files of docs/design.md: {} with no error; {} errors at \
             names the examples leave out, {} on lines marked as mistakes\n  \
             NOT looked up: {} fragments and files with no path, {} excerpts, {} examples of \
             later features",
            self.whole_files,
            self.clean,
            self.left_out,
            self.marked,
            self.counts.fragments,
            self.counts.excerpts,
            self.counts.later,
        )
    }
}

/// Looks up the names of every whole file of `extracted`: what that covered, when each file has
/// just the errors of its marked lines and of its entry in `list`, else a report of every one
/// that hasn't, and of every name of `list` that its example gives no error at.
pub(crate) fn check_all(extracted: &ExtractionResult, list: &[LeftOut]) -> Result<Summary, String> {
    let (files, counts) = whole_files(extracted);
    let mut summary = Summary {
        whole_files: files.len(),
        counts,
        clean: 0,
        left_out: 0,
        marked: 0,
    };
    let mut wrong = Vec::new();
    // Every name of the list, until its example gives an error at it.
    let mut unmet: Vec<(&LeftOut, Code, &str)> = list
        .iter()
        .flat_map(|entry| entry.names().map(move |(code, name)| (entry, code, name)))
        .collect();
    for file in &files {
        let (errors, marked) = look_up(file, &files);
        summary.clean += usize::from(errors.is_empty());
        for error in errors {
            let listed = list.iter().any(|entry| {
                entry.is_of(file)
                    && entry
                        .names()
                        .any(|(code, name)| code == error.code && name == error.written)
            });
            if listed {
                summary.left_out += 1;
                unmet.retain(|(entry, code, name)| {
                    !(entry.is_of(file) && *code == error.code && *name == error.written)
                });
            } else if marked.contains(&error.line) {
                summary.marked += 1;
            } else {
                wrong.push(format!(
                    "{}: {} (under \"{}\")\n  {:?} at `{}`: {}",
                    file.example.doc_line(error.line),
                    file.path,
                    file.under(),
                    error.code,
                    error.written,
                    error.message,
                ));
            }
        }
    }
    wrong.extend(unmet.into_iter().map(|(entry, code, name)| {
        format!(
            "{} (under \"{}\")\n  no {code:?} at `{name}`, which the list says it leaves out: {}",
            entry.file, entry.under, entry.why
        )
    }));
    if wrong.is_empty() {
        return Ok(summary);
    }
    Err(format!(
        "the errors that name lookup gives the whole files of docs/design.md differ in {} places \
         from the ones they're meant to have:\n\n{}",
        wrong.len(),
        wrong.join("\n\n")
    ))
}

/// The errors of `file` in its project but its syntax errors, in the order they stand, and its
/// 1-based lines that the document marks as mistakes.
fn look_up(file: &WholeFile<'_>, files: &[WholeFile<'_>]) -> (Vec<NameError>, Vec<usize>) {
    let db = project_of(file, files);
    let code = file.example.code.as_str();
    let source = db
        .laros_file(&file_path(file.path))
        .expect("a `.lr` file is Laros source");
    let locate = DbLocate::new(&db);
    let mut errors: Vec<(u32, NameError)> = front_end_diagnostics(&db, source)
        .iter()
        // `laros-syntax` checks the syntax errors, a real file's `...` among them.
        .filter(|d| !d.code.as_str().starts_with('S'))
        .map(|d| {
            let error = |written, line| NameError {
                code: d.code,
                written,
                line,
                message: d.code.message_in(&d.args, &locate),
            };
            // An error at the file as a whole stands at no text of it: the list names its path, which
            // is the example's first line.
            if let Anchor::File(at) = &d.anchor {
                return (0, error(at.to_string(), 1));
            }
            let range = locate.range(&d.anchor).expect("an error of a printed file");
            let start = usize::from(range.start());
            let error = error(as_written(&code[range]), line_of(code, start));
            (u32::from(range.start()), error)
        })
        .collect();
    errors.sort_by_key(|(start, _)| *start);
    let errors = errors.into_iter().map(|(_, error)| error).collect();
    (errors, marked_lines(&parse(&db, source).syntax(), code))
}

/// `text`, where an error stands, as the list names it: a component's error stands at its whole
/// element, which its tag's start names.
fn as_written(text: &str) -> String {
    let end = text
        .starts_with('<')
        .then(|| text[1..].find(|c: char| !c.is_alphanumeric()))
        .flatten()
        .map_or(text.len(), |n| n + 1);
    String::from(&text[..end])
}

/// The 1-based lines of `code` that a comment marks as a mistake: `<!-- error` or
/// `<!-- syntax error` (Language specification → How to read this specification → Marks and
/// examples).
pub(crate) fn marked_lines(root: &SyntaxNode, code: &str) -> Vec<usize> {
    root.descendants_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .filter(|token| token.kind() == SyntaxKind::COMMENT)
        .filter(|token| {
            let inside = token.text().trim_start_matches("<!--").trim_start();
            let inside = inside.strip_prefix("syntax ").unwrap_or(inside);
            // Not a comment that only starts with a longer word, like `errors are printed`.
            inside
                .strip_prefix("error")
                .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
        })
        .map(|token| line_of(code, usize::from(token.text_range().start())))
        .collect()
}

/// The 1-based line of `text` that byte `offset` stands on.
pub(crate) fn line_of(text: &str, offset: usize) -> usize {
    1 + text[..offset].matches('\n').count()
}
