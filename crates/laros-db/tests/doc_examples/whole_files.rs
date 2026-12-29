//! Which of the document's examples are whole files, whose names can be looked up.

use laros_docs::{DocExample, Entry, ExtractionResult, choose_entry};
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

/// An example that is a whole file of an app, and where it stands in that app.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WholeFile<'a> {
    pub(crate) path: &'a str,
    pub(crate) example: &'a DocExample,
    /// How many examples before it name the same path under the same heading.
    pub(crate) nth: usize,
}

impl WholeFile<'_> {
    /// The heading the example stands under, the innermost one.
    pub(crate) fn under(&self) -> &str {
        heading_of(self.example)
    }
}

fn heading_of(example: &DocExample) -> &str {
    example.headings.last().map_or("", String::as_str)
}

/// How the examples of the document divide: every one is in exactly one of these counts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Counts {
    pub(crate) whole_files: usize,
    /// Copies of a part of another example, which is looked up where it's whole.
    pub(crate) excerpts: usize,
    /// Examples of a feature that ships later, which v1 refuses.
    pub(crate) later: usize,
    /// Fragments, and files that don't say where they stand, so not what they may hold.
    pub(crate) fragments: usize,
}

/// The whole files among the examples, in the document's order.
///
/// **An example is a whole file when its first line names its path**, as in
/// `<!-- routes/page.lr -->`, and its code is a file's. The name decides what the file may hold
/// and where its imports lead, so an example without one can't be looked up. A `...` in it
/// leaves out code, and what that code would declare is listed in [`crate::left_out`].
pub(crate) fn whole_files(extracted: &ExtractionResult) -> (Vec<WholeFile<'_>>, Counts) {
    let mut files: Vec<WholeFile<'_>> = Vec::new();
    let mut counts = Counts::default();
    for example in &extracted.examples {
        if example.is_excerpt {
            counts.excerpts += 1;
        } else if example.is_later() {
            counts.later += 1;
        } else if let Some(path) = path_of(&example.code)
            && choose_entry(&example.code) == Entry::File
        {
            let nth = files
                .iter()
                .filter(|before| before.path == path && before.under() == heading_of(example))
                .count();
            files.push(WholeFile { path, example, nth });
        } else {
            counts.fragments += 1;
        }
    }
    counts.whole_files = files.len();
    (files, counts)
}

/// The path an example's first line names: the first word of a comment, when it's a `.lr`
/// file's, before the comment's end, a `:` or a `,`.
pub(crate) fn path_of(code: &str) -> Option<&str> {
    let first = code.lines().find(|line| !line.trim().is_empty())?;
    let inside = first.trim_start().strip_prefix("<!--")?.trim_start();
    let path = inside
        .split(|c: char| c.is_whitespace() || c == ':' || c == ',')
        .next()?;
    path.ends_with(".lr").then_some(path)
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
