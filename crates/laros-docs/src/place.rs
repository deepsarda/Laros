//! Naming a place in the design document.

use std::fmt;

/// The design document's path from the workspace root.
pub const DESIGN_DOC_PATH: &str = "docs/design.md";

/// A 1-based line of the design document, printed as the document's path, a colon and the
/// line, which a terminal or an editor opens.
///
/// It names a line **found in the document by the run that prints it**, so it's never out of
/// date. A line number written in source goes stale with the next edit above it, and
/// `cargo xtask citations --check` rejects one; a report that must name a line holds a
/// `DocLine` instead, and this is the one place that spells it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DocLine(pub usize);

impl fmt::Display for DocLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{DESIGN_DOC_PATH}:{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_prints_as_the_documents_path_a_colon_and_its_number() {
        // Built from parts: written whole, it would be the citation xtask rejects.
        assert_eq!(
            DocLine(120).to_string(),
            ["docs/design.md", "120"].join(":")
        );
    }
}
