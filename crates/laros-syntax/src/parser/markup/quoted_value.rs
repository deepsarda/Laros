//! A quoted attribute value, and where it ends (Language specification → Markup → Attributes).
//!
//! It may span lines, so a value left open can't be told by its line's end. **The next `"` tells**,
//! by where it stands: on the value's own line it closes the value, unless it opens the next one
//! (`class="a id="b"`), and on a later line it does when what follows it may follow a value. One
//! left open ends at its line, so the lines below read as if it weren't there.

use crate::lexer::{Mode, escape_len, starts_hole};
use crate::parser::Parser;
use crate::parser::markup::insertion_end::insertion_end;
use crate::parser::markup::next_attribute::starts_attribute;

/// A quoted value whose `"` was read. The grammar and the skipper ask it for each
/// [part](Self::part), so both end it at the same place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) struct QuotedValue {
    /// Where the line ends that it opens on, or that a hole in it is closed on, further down.
    line_end: usize,
    /// Where the line ends that its last hole opens on.
    hole_line: Option<usize>,
    /// The next `"` on that line opens another value: this one was left open.
    left_open: bool,
}

/// What stands at the cursor in a quoted value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) enum ValuePart {
    /// Its text, up to this byte.
    Text(usize),
    /// A hole in it: an `@{ }`, or a `${ }` that's meant for one.
    Insertion,
    /// The `"` that closes it.
    Close,
    /// The end of its line, where it ends because it was left open.
    CutAtLine,
}

impl QuotedValue {
    /// The value whose opening `"` is at byte `quote`.
    pub(in crate::parser) fn opened_at(p: &mut Parser<'_>, quote: usize) -> Self {
        Self {
            line_end: p.end_of_line_at(quote),
            hole_line: None,
            left_open: false,
        }
    }

    /// What of it stands at the cursor, which is in its text or at its end.
    pub(in crate::parser) fn part(&mut self, p: &mut Parser<'_>) -> ValuePart {
        let part = self.part_at(p, p.offset());
        self.hole_line = (part == ValuePart::Insertion).then(|| p.end_of_line());
        part
    }

    fn part_at(&mut self, p: &mut Parser<'_>, at: usize) -> ValuePart {
        let text = p.text();
        if self.hole_line.is_some_and(|line_end| at > line_end) {
            self.line_end = p.end_of_line_at(at);
        }
        let on_own_line = at <= self.line_end;
        if on_own_line && !self.left_open {
            if let Some(stop) = next_stop(text, at, self.line_end) {
                self.left_open = opens_another(text, stop);
                if !self.left_open {
                    return part_up_to(text, at, stop);
                }
            } else if let Some(quote) = p.closing_quote_below(self.line_end) {
                return part_up_to(text, at, next_stop(text, at, quote).unwrap_or(quote));
            }
        } else if !on_own_line && let Some(quote) = p.closing_quote_below(at) {
            return part_up_to(text, at, next_stop(text, at, quote).unwrap_or(quote));
        }
        // Left open: what's left of the line is its text, whatever that was meant for.
        let line_end = if on_own_line {
            self.line_end
        } else {
            p.end_of_line_at(at)
        };
        if at < line_end {
            ValuePart::Text(line_end)
        } else {
            ValuePart::CutAtLine
        }
    }
}

/// Where the text from byte `at` to byte `end` has something that isn't plain: a `"`, a
/// [hole](starts_hole), or an [escape](escape_len).
fn next_stop(text: &str, at: usize, end: usize) -> Option<usize> {
    let line = &text[at..end];
    let is_stop = |&(i, c): &(usize, &str)| match c {
        "\"" => true,
        "\\" => escape_len(text, at + i).is_some(),
        _ => starts_hole(&line.as_bytes()[i..]),
    };
    let (stop, _) = line.match_indices(['"', '\\', '@', '$']).find(is_stop)?;
    Some(at + stop)
}

/// What stands at byte `at` of `text`, when the next [stop](next_stop) is at byte `stop`.
fn part_up_to(text: &str, at: usize, stop: usize) -> ValuePart {
    let rest = &text[at..];
    if at < stop {
        ValuePart::Text(stop)
    } else if let Some(len) = escape_len(text, at) {
        ValuePart::Text(at + len)
    } else if starts_hole(rest.as_bytes()) {
        ValuePart::Insertion
    } else {
        ValuePart::Close
    }
}

/// Whether the `"` at byte `quote`, on the line of a value, opens the value of the next attribute:
/// it's straight after a `=`, and what follows it follows no value. In `href="/search?q="` it
/// closes.
fn opens_another(text: &str, quote: usize) -> bool {
    text[quote..].starts_with('"')
        && text[..quote].ends_with('=')
        && !follows_a_value(&text[quote + 1..])
}

/// Whether `rest` may stand right after an attribute's value: white space, a comment, which counts as
/// some (Language specification → Lexical structure → Comments, rule 1), or the tag's `>` or `/>`. A
/// `/` alone starts a value, as in `href="/about"`.
pub(super) fn follows_a_value(rest: &str) -> bool {
    rest.starts_with(char::is_whitespace)
        || [">", "/>", "<!--"]
            .iter()
            .any(|next| rest.starts_with(next))
}

/// Whether `rest`, what follows a `"`, may follow the one that closes an attribute's value: more of the
/// tag, or another attribute right after it, whose blank is missing.
pub(in crate::parser) fn may_end_quoted_value(rest: &str) -> bool {
    rest.is_empty() || follows_a_value(rest) || starts_attribute(rest)
}

/// The first `"` below a line, outside the code of a hole, as the last search found it. Each
/// value left open asks for it, and so does each line of a value that spans lines, so one found is
/// kept: the search is the same from every place between where it started and the `"`.
#[derive(Debug, Default)]
pub(in crate::parser) struct QuoteBelow(Option<FoundQuote>);

#[derive(Debug, Clone, Copy)]
struct FoundQuote {
    /// Where the search started.
    from: usize,
    /// Where the `"` stands, or the end of the text when there's none.
    at: usize,
    /// Whether it closes a value that spans the lines up to it.
    closes: bool,
}

impl Parser<'_> {
    /// Where the `"` stands that closes a value whose text goes on at byte `from`, on a line below
    /// its first: the next one, if what follows it may follow a value, or the file ends there. Code
    /// in a hole of one line has no line below.
    fn closing_quote_below(&mut self, from: usize) -> Option<usize> {
        if self.in_one_line_hole() {
            return None;
        }
        let known = self.quote_below.0;
        let found = match known.filter(|known| (known.from..=known.at).contains(&from)) {
            Some(known) => known,
            None => self.find_quote_below(from),
        };
        self.quote_below.0 = Some(found);
        found.closes.then_some(found.at)
    }

    fn find_quote_below(&mut self, from: usize) -> FoundQuote {
        let text = self.text();
        let mut at = from;
        // Where the line ends that holds a hole which isn't closed on it.
        let mut left_open_to = from;
        while let Some(stop) = next_stop(text, at, text.len()) {
            let rest = &text[stop + 1..];
            if text[stop..].starts_with('"') {
                return FoundQuote {
                    from,
                    at: stop,
                    closes: rest.is_empty() || follows_a_value(rest),
                };
            }
            at = stop + escape_len(text, stop).unwrap_or("@{".len());
            if starts_hole(&text.as_bytes()[stop..]) && at > left_open_to {
                // The code of one sits on its line. When it isn't closed there, a `"` on the line
                // may be the value's.
                let line_end = self.end_of_line_at(at);
                let end = insertion_end(self, at, line_end)
                    .or_else(|| self.end_of_hole_left_open(at, Mode::AttrText))
                    .or_else(|| self.close_of_hole_below(at, Mode::AttrText));
                match end {
                    Some(end) => at = end,
                    None => left_open_to = line_end,
                }
            }
        }
        FoundQuote {
            from,
            at: text.len(),
            closes: false,
        }
    }
}
