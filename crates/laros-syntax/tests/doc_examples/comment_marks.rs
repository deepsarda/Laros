//! Reading an example's marks from its tree.
//!
//! A mark is a comment, so the parser's own tokens say where one is: a `"` in a tag's text opens
//! no string there, and a second reader of the text that thought it did would lose every mark
//! after it.

use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use crate::check::{SyntaxFinding, line_of};

/// The 1-based lines an example marks, each once and in order, by what the mark says stands on
/// them (Language specification → How to read this specification → Marks and examples).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Marks {
    /// The lines marked `<!-- syntax error`.
    pub(crate) syntax_errors: Vec<usize>,
    /// The lines marked `<!-- error`.
    pub(crate) errors: Vec<usize>,
    /// The lines marked `<!-- warning`.
    pub(crate) warnings: Vec<usize>,
}

/// The marks of the example `code`, whose tree is `root` and whose syntax errors are `errors`: a
/// comment that starts with a mark's words marks the line it starts on.
///
/// **A mark the broken code swallowed is still one.** An unclosed `url(` or an unclosed string
/// runs to its line's end, and so takes in the very comment that says it's unclosed. So a
/// `<!-- syntax error` in a token that isn't a comment marks its line when a syntax error starts
/// there. With none there it's text, like a string's that shows how a mark is written.
pub(crate) fn read_marks(root: &SyntaxNode, code: &str, errors: &[SyntaxFinding]) -> Marks {
    let mut marks = Marks::default();
    for token in root
        .descendants_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        let start = usize::from(token.text_range().start());
        if token.kind() == SyntaxKind::COMMENT {
            if let Some(kind) = token.text().strip_prefix("<!--").and_then(mark_kind) {
                marks.add(kind, line_of(code, start));
            }
            continue;
        }
        for (at, open) in token.text().match_indices("<!--") {
            let line = line_of(code, start + at);
            if mark_kind(&token.text()[at + open.len()..]) == Some(MarkKind::SyntaxError)
                && errors.iter().any(|error| error.line == Some(line))
            {
                marks.add(MarkKind::SyntaxError, line);
            }
        }
    }
    marks
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MarkKind {
    SyntaxError,
    Error,
    Warning,
}

impl Marks {
    /// Marks `line`, the last one read or one below it.
    fn add(&mut self, kind: MarkKind, line: usize) {
        let lines = match kind {
            MarkKind::SyntaxError => &mut self.syntax_errors,
            MarkKind::Error => &mut self.errors,
            MarkKind::Warning => &mut self.warnings,
        };
        if lines.last() != Some(&line) {
            lines.push(line);
        }
    }
}

/// The mark that a comment is, from `inside`, its text after the `<!--`: one that starts with
/// the mark's words, whole, so `<!-- errors are printed -->` is none.
fn mark_kind(inside: &str) -> Option<MarkKind> {
    let inside = inside.trim_start_matches([' ', '\t']);
    [
        ("syntax error", MarkKind::SyntaxError),
        ("error", MarkKind::Error),
        ("warning", MarkKind::Warning),
    ]
    .into_iter()
    .find_map(|(words, kind)| {
        let rest = inside.strip_prefix(words)?;
        (!rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')).then_some(kind)
    })
}
