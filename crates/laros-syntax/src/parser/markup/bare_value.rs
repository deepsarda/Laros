//! Where an attribute's value written with neither quotes nor `@{ }` ends: "An unquoted value runs
//! to the next white space, `>` or `/>`, and none of those ends it inside brackets that close on
//! the same line". "On an element that isn't a void one, a value that is `/`, or that has another
//! `/` in it, ends at the `>` alone", which keeps HTML's paths whole (Language specification →
//! Markup → Attributes).

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::lexer::{CommentEnd, refused_comment_end};
use crate::parser::Parser;

use super::attr_fix::is_component;
use super::is_void_element;
use super::next_attribute::attributes_at;

/// How far a value with no quotes was read.
#[derive(Debug, Default)]
pub(in crate::parser) struct BareValue {
    /// Where the outermost of the brackets read so far that close on their line does.
    closes: usize,
    /// It holds white space, inside brackets: a list or a call.
    pub(super) spaced: bool,
    /// A bracket in it doesn't close on its line.
    pub(super) left_open: bool,
    /// Where it starts.
    start: usize,
    /// It's on an element with a closing tag of its own, so a `/>` after a path like `/x` holds
    /// the path's last `/`.
    may_be_path: bool,
    /// A `/` stands in it. The code in braces has its own: one there divides.
    has_slash: bool,
}

impl BareValue {
    /// The value at byte `start`, not read yet, of an attribute of the tag named `tag`.
    pub(in crate::parser) fn new(tag: &str, start: usize) -> Self {
        Self {
            start,
            may_be_path: may_hold_path(tag),
            ..Self::default()
        }
    }

    /// Where the part of the value that starts at byte `start` ends: before what ends the value,
    /// a `<`, or a `{` or `@{`, whose code is taken on its own. The `>` of a `=>` ends nothing.
    pub(in crate::parser) fn part_end(&mut self, p: &mut Parser<'_>, start: usize) -> usize {
        let bytes = p.text_in_reach().as_bytes();
        for at in start..bytes.len() {
            let in_brackets = at < self.closes;
            match bytes[at] {
                b' ' | b'\t' if in_brackets => self.spaced = true,
                b'(' | b'[' if !in_brackets => match p.closes_on_line(at) {
                    Some(close) => self.closes = close,
                    None => self.left_open = true,
                },
                b'{' => return at,
                b'@' if bytes.get(at + 1) == Some(&b'{') => return at,
                b'/' if in_brackets => self.has_slash = true,
                _ if in_brackets => {}
                b' ' | b'\t' | b'\r' | b'\n' | b'<' => return at,
                b'>' if at == start || bytes[at - 1] != b'=' => return at,
                b'/' if bytes.get(at + 1) == Some(&b'>')
                    && !(self.may_be_path && (self.has_slash || at == self.start)) =>
                {
                    return at;
                }
                b'/' => self.has_slash = true,
                _ => {}
            }
        }
        bytes.len()
    }
}

/// Whether an attribute's value on the tag named `tag` may hold the `/` of a `/>` after it: on a
/// component or a void element, that closes the tag.
fn may_hold_path(tag: &str) -> bool {
    !is_component(tag) && !is_void_element(tag)
}

/// Whether the `/` of the `/>` at the cursor is an attribute's whole value, on the tag named
/// `tag`: the usual link home, `<a href=/>Home</a>`. After white space, as in `<a href= />`, the
/// value is missing, and the `/>` closes the tag as it does in any other.
pub(in crate::parser) fn at_root_path(p: &mut Parser<'_>, tag: &str) -> bool {
    let at = p.offset();
    p.at(SyntaxKind::SLASH_GT)
        && p.current_token_start() == at
        && p.text()[..at].ends_with('=')
        && may_hold_path(tag)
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

/// Where the comment ends that the `/*` at byte `start` of `text` starts in a value's place, if it
/// starts one. The search stops at another `/*`, so however many there are, each byte is looked at
/// once.
///
/// One that isn't closed hides the rest of the line, up to the tag's end. Where that end or whole
/// attributes follow its first word, a `/*` may as well be a path: `path=/* id="c"`.
pub(super) fn comment_end(text: &str, start: usize) -> Option<usize> {
    let body = text[start..].strip_prefix("/*")?;
    let (end, how) = refused_comment_end(text, start);
    let closed = (how == CommentEnd::Closed).then_some(end);
    if closed.is_some_and(|end| !text[start..end].contains('\n')) {
        return closed;
    }
    let word = body.find(|c: char| c.is_whitespace() || matches!(c, '<' | '>'))?;
    let next = body[word..].trim_start_matches([' ', '\t']);
    let may_be_path = next.starts_with(['\r', '\n', '<', '>'])
        || attributes_at(text, text.len() - next.len()).in_a_tag;
    let hidden = || text[..end].trim_end().len();
    (!may_be_path).then(|| closed.unwrap_or_else(hidden))
}

/// Where the rest of the value at `start..end` ends in its tag, when the value left a `(` or a `[`
/// open that closes there. Nothing past the next `=` is looked at, which another attribute's value
/// follows.
pub(super) fn rest_in_brackets(text: &str, start: usize, end: usize) -> Option<usize> {
    let mut open = Vec::new();
    let bytes = text.as_bytes();
    for at in start..bytes.len() {
        if at >= end && open.is_empty() {
            return None;
        }
        match bytes[at] {
            b'(' => open.push(b')'),
            b'[' => open.push(b']'),
            b'<' => return None,
            b'>' if bytes[at - 1] != b'=' => return None,
            b'=' if at >= end && bytes.get(at + 1) != Some(&b'>') => return None,
            close if open.last() == Some(&close) => {
                open.pop();
                if at >= end && open.is_empty() {
                    return Some(at + 1);
                }
            }
            _ => {}
        }
    }
    None
}
