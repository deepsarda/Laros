//! Where an attribute's value written with neither quotes nor `@{ }` ends: "An unquoted value runs
//! to the next white space, `>` or `/>`, and none of those ends it inside brackets that close on
//! the same line" (Language specification → Markup → Attributes).

use std::collections::BTreeMap;

use crate::parser::Parser;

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

/// The brackets of a line that close on it, read once for all the values on the line.
#[derive(Debug, Default)]
pub(crate) struct ClosedBrackets {
    /// The text read: from a value's bracket to the line's end.
    from: usize,
    to: usize,
    /// Where each opens and closes, sorted.
    pairs: Vec<(usize, usize)>,
}

impl ClosedBrackets {
    /// Reads the line from byte `from`. A bracket in a string is text, and so is a close that no
    /// bracket waits for.
    fn read(text: &str, from: usize) -> Self {
        let line = text[from..].split('\n').next().unwrap_or_default();
        let bytes = line.as_bytes();
        let last_quote = line.rfind('"').unwrap_or(0);
        // The brackets open so far, by what closes each, and how many wait for each close.
        let mut open: Vec<(u8, usize)> = Vec::new();
        let mut waiting: BTreeMap<u8, usize> = BTreeMap::new();
        let mut pairs = Vec::new();
        let mut in_string = false;
        for (at, &byte) in bytes.iter().enumerate() {
            let close = match byte {
                b'"' => {
                    in_string = !in_string && at < last_quote;
                    continue;
                }
                _ if in_string => continue,
                b'(' => b')',
                b'[' => b']',
                b'{' => b'}',
                b')' | b']' | b'}' => {
                    // One left open inside it closes nowhere.
                    while waiting.get(&byte).is_some_and(|&count| count > 0) {
                        let Some((close, opened)) = open.pop() else {
                            break;
                        };
                        *waiting.entry(close).or_default() -= 1;
                        if close == byte {
                            pairs.push((from + opened, from + at));
                            break;
                        }
                    }
                    continue;
                }
                _ => continue,
            };
            open.push((close, at));
            *waiting.entry(close).or_default() += 1;
        }
        pairs.sort_unstable();
        Self {
            from,
            to: from + line.len(),
            pairs,
        }
    }
}

impl Parser<'_> {
    /// Where the bracket that opens at byte `open`, in an attribute's value or a header without its
    /// parentheses, closes, if it does on its line.
    pub(in crate::parser) fn closes_on_line(&mut self, open: usize) -> Option<usize> {
        let read = &self.closed_brackets;
        if open < read.from || open >= read.to {
            self.closed_brackets = ClosedBrackets::read(self.text(), open);
        }
        let pairs = &self.closed_brackets.pairs;
        let found = pairs.binary_search_by_key(&open, |&(opened, _)| opened);
        found.ok().map(|at| pairs[at].1)
    }
}
