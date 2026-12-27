//! Where an attribute's value written with neither quotes nor `@{ }` ends: "An unquoted value runs
//! to the next white space, `>` or `/>`, and none of those ends it inside brackets that close on
//! the same line" (Language specification → Markup → Attributes).

use crate::parser::Parser;
use crate::parser::parts::end_of_brackets;

/// How far a value with no quotes was read.
#[derive(Debug, Default)]
pub(in crate::parser) struct BareValue {
    /// Where the outermost of the brackets read so far that close on their line does.
    closes: usize,
    /// A bracket in it doesn't close on its line.
    pub(super) left_open: bool,
}

impl BareValue {
    /// Where the part of the value that starts at byte `start` ends: before what ends the value,
    /// a `<`, or a `{` or `@{`, whose code is taken on its own. The `>` of a `=>` ends nothing.
    pub(in crate::parser) fn part_end(&mut self, p: &mut Parser<'_>, start: usize) -> usize {
        let bytes = p.text_in_reach().as_bytes();
        for at in start..bytes.len() {
            let in_brackets = at < self.closes;
            match bytes[at] {
                b'(' | b'[' if !in_brackets => match p.closes_on_line(at) {
                    Some(close) => self.closes = close,
                    None => self.left_open = true,
                },
                b'{' => return at,
                b'@' if bytes.get(at + 1) == Some(&b'{') => return at,
                _ if in_brackets => {}
                b' ' | b'\t' | b'\r' | b'\n' | b'<' => return at,
                b'>' if at == start || bytes[at - 1] != b'=' => return at,
                b'/' if bytes.get(at + 1) == Some(&b'>') => return at,
                _ => {}
            }
        }
        bytes.len()
    }
}

impl Parser<'_> {
    /// Where the bracket that opens at byte `open`, in an attribute's value or a header without its
    /// parentheses, closes, if it does on its line.
    pub(in crate::parser) fn closes_on_line(&mut self, open: usize) -> Option<usize> {
        let line_end = self.end_of_line_at(open);
        let end = self.with_text_to(line_end, |p| end_of_brackets(p, open))?;
        Some(end - 1)
    }
}
