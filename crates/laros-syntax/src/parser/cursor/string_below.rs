//! A `"""` string in the code of a one-line hole: `"@{b ?? """`, its lines, and `"""}"` (Language
//! specification → Lexical structure → Literals → Strings, rule 5).
//!
//! The hole goes on over several lines then, which is its one mistake. **Where that string isn't closed in
//! the hole, there is none**, and the last of the three quotes ends the text around the hole: an empty
//! string stands before it, and the hole's `}` was forgotten.
//!
//! The next `"""` of the file tells. It starts its line where it closes the string, and the hole's `}` comes
//! after it on that line. In a hole left open, it's one that opens another string further down.

use std::cell::Cell;

use crate::parser::Parser;

use super::hole::find_unescaped;

const QUOTES: &str = "\"\"\"";

/// Where the `"""` stands that was looked for last, and the byte it was looked for from: the end of the
/// file where there's none. However many holes ask, the text is read once.
#[derive(Debug, Default)]
pub(super) struct NextQuotes(Cell<Option<(usize, usize)>>);

impl NextQuotes {
    /// Where the first `"""` starts in `text` from byte `at` on, or where the text ends.
    fn after(&self, text: &str, at: usize) -> usize {
        if let Some((from, quotes)) = self.0.get()
            && (from..=quotes).contains(&at)
        {
            return quotes;
        }
        let quotes = find_unescaped(&text[at..], QUOTES).map_or(text.len(), |quotes| at + quotes);
        self.0.set(Some((at, quotes)));
        quotes
    }
}

impl Parser<'_> {
    /// Where the `}` stands of the hole that holds a `"""` string, when the `"""` that ends at byte `opening`
    /// opens one there that's closed in the hole, on a line below. That many `braces` are open in the hole's
    /// code before it.
    pub(super) fn close_after_string(&self, opening: usize, braces: usize) -> Option<usize> {
        let text = self.text();
        let is_blank = |text: &str| text.bytes().all(|byte| matches!(byte, b' ' | b'\t'));
        let line_end = self.end_of_line_at(opening);
        if !is_blank(&text[opening..line_end]) {
            return None;
        }
        let closing = self.left_open_holes.next_quotes.after(text, line_end);
        let lines = &text[line_end..closing];
        let starts_line = lines
            .rfind('\n')
            .is_some_and(|at| is_blank(&lines[at + 1..]));
        let after = (closing + QUOTES.len()).min(text.len());
        let rest = &text[after..self.end_of_line_at(after)];
        close_of_hole(rest, braces)
            .filter(|_| starts_line)
            .map(|close| after + close)
    }
}

/// Where the `}` of a hole stands in `code`, the rest of a line, with that many `braces` open in the hole
/// before it. A `}` in a string is none.
fn close_of_hole(code: &str, mut braces: usize) -> Option<usize> {
    let mut at = 0;
    while let Some(mark) = code[at..].find(['"', '{', '}']) {
        at += mark;
        match code.as_bytes()[at] {
            b'{' => braces += 1,
            b'}' if braces == 0 => return Some(at),
            b'}' => braces -= 1,
            _ => at += 1 + find_unescaped(&code[at + 1..], "\"")?,
        }
        at += 1;
    }
    None
}
