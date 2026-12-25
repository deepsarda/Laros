//! Where the comments of a text end.
//!
//! The lexer reads a comment whole, and one that's left open to the end of the text. In a file of lines
//! like `a("@{/* }")`, a look ahead from each line meets the next one's, and would read the rest of the file
//! each time. So the ends of all of them are found at once, when the first is asked for.

use std::cell::OnceCell;
use std::collections::BTreeMap;

use crate::lexer::Src;

/// Where the comments of `text` end.
#[derive(Debug)]
pub(crate) struct CommentEnds<'a> {
    text: &'a str,
    /// Where each `<!--` ends that has a `-->` of its own, by where it starts.
    nested: OnceCell<BTreeMap<usize, usize>>,
    /// Where each `*/` ends, in order.
    blocks: OnceCell<Vec<usize>>,
}

impl<'a> CommentEnds<'a> {
    pub(crate) const fn of(text: &'a str) -> Self {
        Self {
            text,
            nested: OnceCell::new(),
            blocks: OnceCell::new(),
        }
    }
}

impl Src<'_> {
    /// Where the `<!--` at byte `start` ends, if it's closed.
    pub(super) fn end_of_nested_comment(self, start: usize) -> Option<usize> {
        let own = CommentEnds::of(self.text);
        let ends = self.comments.unwrap_or(&own);
        let nested = ends.nested.get_or_init(|| nested_ends(ends.text));
        let end = nested.get(&start).copied();
        end.filter(|&end| end <= self.text.len())
    }

    /// Where the `/*` at byte `start` ends, if it's closed: with the next `*/`.
    pub(super) fn end_of_block_comment(self, start: usize) -> Option<usize> {
        let own = CommentEnds::of(self.text);
        let ends = self.comments.unwrap_or(&own);
        let blocks = ends.blocks.get_or_init(|| {
            let closes = ends.text.match_indices("*/");
            closes.map(|(at, close)| at + close.len()).collect()
        });
        // The `*/` in `/*/` shares its star, and closes nothing.
        let next = blocks.partition_point(|&end| end < start + "/**/".len());
        let end = blocks.get(next).copied();
        end.filter(|&end| end <= self.text.len())
    }
}

/// Where each `<!--` in `text` ends that's closed. One inside another is closed first.
fn nested_ends(text: &str) -> BTreeMap<usize, usize> {
    let mut open = Vec::new();
    let mut ends = BTreeMap::new();
    let mut from = 0;
    while let Some(dashes) = text[from..].find("--").map(|at| from + at) {
        if text[from..dashes].ends_with("<!") {
            open.push(dashes - "<!".len());
            from = dashes + "--".len();
        } else if text[dashes..].starts_with("-->") {
            from = dashes + "-->".len();
            ends.extend(open.pop().map(|start| (start, from)));
        } else {
            from = dashes + "-".len();
        }
    }
    ends
}
