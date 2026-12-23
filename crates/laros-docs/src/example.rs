//! What extraction gives: each Laros example of the document, and the count of what it skipped.

use crate::place::DocLine;

/// The mark a heading carries when the feature its section designs isn't in v1 (Language
/// specification → How to read this specification → Marks and examples).
const LATER_MARK: &str = "*(later)*";

/// One extracted Laros code example from `docs/design.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocExample {
    /// The line of the opening fence.
    pub start_line: DocLine,
    /// The line of the closing fence.
    pub end_line: DocLine,
    /// The headings the example stands under, of every level, outermost first: its tab, its
    /// section, and each subsection down to its own. Empty before the first heading.
    pub headings: Vec<String>,
    /// Raw normalized LF snippet text (without fences).
    pub code: String,
    /// Expected terminal message fence immediately following the example, if any.
    pub expected_messages: Option<String>,
    /// Whether the snippet header marks it as an excerpt of a larger file.
    pub is_excerpt: bool,
}

impl DocExample {
    /// The document's line that holds line `line` of the example, counted from 1.
    #[must_use]
    pub fn doc_line(&self, line: usize) -> DocLine {
        // The example's first line is the one after its opening fence.
        DocLine(self.start_line.0 + line)
    }

    /// Where the example stands, as the document cites a section: its headings, outermost
    /// first, with `→` between them; `(root)` before the first heading.
    #[must_use]
    pub fn section(&self) -> String {
        if self.headings.is_empty() {
            return String::from("(root)");
        }
        self.headings.join(" → ")
    }

    /// Whether the example shows a feature that ships later: it stands in a section whose
    /// heading carries the mark *(later)*, or in a subsection of one, at any level.
    #[must_use]
    pub fn is_later(&self) -> bool {
        self.headings
            .iter()
            .any(|heading| heading.contains(LATER_MARK))
    }
}

/// Extraction summary returned alongside the parsed examples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractionResult {
    pub examples: Vec<DocExample>,
    /// The fences in another language, by their tags.
    pub tagged_fences: usize,
    /// The fences of messages that follow an example, each one an example's
    /// [`expected_messages`](DocExample::expected_messages).
    pub paired_message_fences: usize,
    /// The fences of messages with something else before them.
    pub standalone_message_fences: usize,
    pub skipped_non_laros: usize,
    pub skipped_empty: usize,
    /// The entries of the non-Laros list that matched no fence, in list order.
    pub unused_non_laros: Vec<&'static str>,
}
