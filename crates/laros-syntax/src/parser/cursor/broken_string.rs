//! What a string left open swallowed (Compiler → 10. The front end → The parser → Recovery,
//! rule 3).
//!
//! A string ends at its line, and the text up to there is its text: in `log.info("abc)`, the `)`
//! too. So everything that text closed or held ends with the line, and the string's error is the
//! one. Until the cursor moves on from the string's end:
//!
//! - **the brackets opened on its line end there**: inside them the text reads as ended
//!   ([`Parser::nth`]), and none of them is reported as unclosed. One that the text doesn't close
//!   and the next line goes on with, like the `{` of `if (a) { "x`, is still open;
//! - **what's missing there isn't reported**: a `,`, a `:`, a `=>`, a body;
//! - **a `{` that ended the line is still a block's**: `if (a == "abc) {` has its body on the lines
//!   below, and without it the body's `}` would close what's around the `if`. Only the production
//!   whose block it is meets it, by asking for it: the header that the text's `)` closed, the `if`
//!   whose block the `}` of a `} else {` closed, or the list or the arm that the lambda or the
//!   pattern before a `=>` is in. The tree has the `{` in
//!   the string's text only, so to anyone else it would be a token of no width;
//! - **an element opened on its line isn't reported as unclosed**, as its closing tag is in that
//!   text. One on a later line still closes it.

use laros_base::{TextRange, TextSize};
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::ast::ClauseKeyword;
use crate::lexer::{Lexed, Mode, Token, ts};
use crate::parser::ahead::token_at;
use crate::parser::closes::{CLOSES, is_close, place};
use crate::parser::cursor::CachedLexed;
use crate::parser::nesting::Open;
use crate::parser::{Nest, Parser, stmt};

/// A string left open, in quotes of any kind, or cut short by a hole left open in it.
#[derive(Debug, Clone, Copy)]
pub(super) struct BrokenString {
    /// Where the string starts.
    start: usize,
    /// Where it ends, with its line.
    end: usize,
    /// How many of the openings around it, from the outermost, go on below its line.
    going_on: usize,
    /// The `{` that ends its text, when it opened a block and the block holds something: with
    /// nothing in it, a node for it would hold no text at all.
    brace: Option<SwallowedBrace>,
}

/// The `{` of a block that a string left open swallowed.
#[derive(Debug, Clone, Copy)]
struct SwallowedBrace {
    /// Where it stands, in the string's text.
    at: usize,
    before: Before,
    /// How many openings are around the block, once those that the string's text closed are.
    depth: usize,
    /// Its owner asked for it: it's the token at the cursor.
    offered: bool,
}

/// What stands before a `{` that opens a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Before {
    /// The `)` of a header or of a parameter list.
    Header,
    /// The `=>` of a lambda, or of an arm.
    Arrow,
    /// The `}` of an `if`'s block and what goes on with the `if`.
    Else(SwallowedElse),
}

/// How the `else` goes on that a string left open swallowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SwallowedElse {
    /// With its block: `} else {`.
    Block,
    /// With another `if`, whose header was swallowed too: `} else if (b) {`.
    If,
}

impl SwallowedElse {
    /// The one that `text`, which stands between the `}` of an `if`'s block and a `{`, writes.
    fn written_in(text: &str) -> Option<Self> {
        let after = text.strip_prefix("else")?;
        if after.is_empty() {
            return Some(Self::Block);
        }
        let header = after.trim_start().strip_prefix("if")?.trim_start();
        let is_if = after.starts_with(char::is_whitespace)
            && header.starts_with('(')
            && header.ends_with(')');
        is_if.then_some(Self::If)
    }
}

impl Parser<'_> {
    /// Records that the string opened at `open` ended with its line, at the cursor. Its error is
    /// reported.
    pub(crate) fn note_broken_string(&mut self, open: TextRange) {
        // In a hole left open before its line's end, the string ends with the hole's value, and the text
        // around the hole goes on.
        if self
            .hole_end
            .is_some_and(|end| end < self.end_of_line_at(end))
        {
            return;
        }
        let (start, end) = (usize::from(open.start()), self.offset);
        let line = self.next_line(start);
        let line_start = self.line_starts[line.saturating_sub(1)];
        self.note_swallowed_closing_tags(line_start);
        let mut swallowed = std::mem::take(&mut self.swallowed);
        swallowed.extend_to(self.text, start, end, &self.nest);
        let going_on = self.openings_going_on(&swallowed, line_start, start);
        let brace = self.swallowed_brace(&swallowed);
        self.swallowed = swallowed;
        self.broken_string = Some(BrokenString {
            start,
            end,
            going_on,
            brace,
        });
        self.drop_lookahead();
        self.last_token_can_end_stmt = true;
    }

    /// How many of the openings around the string left open from byte `start` to the cursor go on
    /// below its line, which starts at byte `line_start`, once its text closed what `swallowed`
    /// holds the closes of. A hole ends with its line. Any other goes on:
    ///
    /// - one opened on the line that the text doesn't close, when the next line goes on with it.
    ///   That line starts with the bracket's close, stands further right than the bracket's line
    ///   (Recovery, rule 4), or follows a `,` that ends the text, as in `f("a,` above `b)`. In the
    ///   last two, the first parse must have found a close below;
    /// - one opened above the line, unless the text closes it for good: a block's `{` follows its
    ///   close there, as in `"a) {`, or the next line stands further left than the string's, with
    ///   no `,` between the two, and doesn't start with its close.
    ///
    /// What ended with a string inside this one, at the same place, stays ended: a line of strings
    /// in the holes of others has each opening looked at once.
    fn openings_going_on(
        &mut self,
        swallowed: &SwallowedBrackets,
        line_start: usize,
        start: usize,
    ) -> usize {
        let next = self.with_whole_text(|p| token_at(p, Mode::Code, p.offset));
        let own_indent = self.line_indent_width(start);
        // The file's end is further left than any line, whatever blanks stand before it.
        let next_indent = match next.kind {
            SyntaxKind::EOF => 0,
            _ => self.line_indent_width(next.start),
        };
        let after_comma = self.text[start..self.offset].trim_end().ends_with(',');
        let is_inside = next.kind != SyntaxKind::EOF && (next_indent > own_indent || after_comma);
        let closes_above = swallowed.opens_block(self.text).is_some()
            || (next_indent < own_indent && !after_comma && next.kind != SyntaxKind::COMMA);
        // The closes left, the first ones in the text gone first.
        let mut closes = swallowed.closes.len();
        let mut going_on = self.nest.len();
        if let Some(inner) = self.broken_string
            && inner.end == self.offset
            && closes == 0
        {
            going_on = going_on.min(inner.going_on);
        }
        let closes_one = is_close(next.kind) && next_indent >= own_indent;
        if !is_inside && !closes_one && !closes_above {
            // The next line goes on with none of them, so all that opened on this one end.
            let above = |open: &Open| usize::from(open.at.start()) < line_start;
            return going_on.min(self.nest.partition_point(above));
        }
        for open in self.nest[..going_on].iter().rev() {
            let at = usize::from(open.at.start());
            let is_hole = self.text[at..].starts_with(['@', '$']);
            let close = open.nest.close().filter(|_| !is_hole);
            let in_text = close.and_then(|close| swallowed.nearest(close, closes));
            if at < line_start && !(closes_above && in_text.is_some() && close != Some(next.kind)) {
                break;
            }
            if let Some(close) = close {
                if let Some(at) = in_text {
                    closes = at;
                } else if (closes_one && next.kind == close)
                    || (is_inside && open.suspect_indent.is_none())
                {
                    break;
                }
            }
            going_on -= 1;
        }
        going_on
    }

    /// The `{` that ends the text of a string, which holds `swallowed`, if it opened a block.
    fn swallowed_brace(&mut self, swallowed: &SwallowedBrackets) -> Option<SwallowedBrace> {
        let (at, before) = swallowed.opens_block(self.text)?;
        let depth = swallowed.depth;
        let closed = self.nest.get(depth).map(|open| open.nest);
        let follows_its_own = match before {
            Before::Header => matches!(closed, Some(Nest::Header | Nest::Paren)),
            Before::Arrow => true,
            Before::Else(_) => closed == Some(Nest::Block),
        };
        if !follows_its_own {
            return None;
        }
        // In the parentheses of a header around it, as in `if (f("a) {`, it's that header's body
        // (Recovery, rule 1).
        let brackets = |open: &&Open| matches!(open.nest, Nest::Paren | Nest::Bracket);
        let around = depth - self.nest[..depth].iter().rev().take_while(brackets).count();
        let depth = match around.checked_sub(1).filter(|_| before == Before::Header) {
            Some(header) if self.nest[header].nest == Nest::Header => header,
            _ => depth,
        };
        self.block_goes_on(at, swallowed.end)
            .then_some(SwallowedBrace {
                at,
                before,
                depth,
                offered: false,
            })
    }

    /// For text that's skipped: how many of the brackets around the string left open before the
    /// cursor it closed, when it opened a block after them.
    pub(crate) fn closed_before_swallowed_block(&self) -> Option<usize> {
        let string = self.broken_string?;
        let swallowed = &self.swallowed;
        debug_assert_eq!((swallowed.start, swallowed.end), (string.start, string.end));
        swallowed
            .opens_block(self.text)
            .map(|_| swallowed.closes.len())
    }

    /// Whether the block whose `{` stands at `brace` holds something after byte `end`, or its own
    /// `}`: the text doesn't end there, nor does what's around the block, as a one-line hole does,
    /// or, in the second parse, the block itself by its indentation (Recovery, rule 4).
    fn block_goes_on(&mut self, brace: usize, end: usize) -> bool {
        if self.in_one_line_hole() {
            return false;
        }
        let next = token_at(self, Mode::Code, end);
        let ends = match next.kind {
            SyntaxKind::EOF | SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET => true,
            // A closing tag, which code never holds.
            SyntaxKind::LT => self.text[next.end..].starts_with('/'),
            _ => false,
        };
        !ends && !self.line_ends_suspect_at(brace, next.kind, next.start)
    }

    /// Whether the cursor stands where a string left open ended, with nothing read since.
    pub(crate) fn at_broken_string_end(&self) -> bool {
        self.broken_string
            .is_some_and(|string| string.end == self.offset)
    }

    /// Goes on past the string left open before the cursor: what the next line has wrong is its
    /// own.
    pub(crate) const fn leave_broken_string(&mut self) {
        self.broken_string = None;
    }

    /// Whether the innermost opening ends at the cursor, with the line of the string left open
    /// there. An element goes on: a closing tag on a later line may close it.
    pub(super) fn ends_with_its_string(&self) -> bool {
        self.string_it_ends_with().is_some()
    }

    /// Where the string left open starts that [ends the innermost opening](Self::ends_with_its_string).
    pub(super) fn string_it_ends_with(&self) -> Option<TextSize> {
        let ended = self.broken_string.filter(|string| {
            string.end == self.offset
                && self.nest.len() > string.going_on
                && !string.brace.is_some_and(|brace| brace.offered)
                && self
                    .nest
                    .last()
                    .is_some_and(|open| open.nest.closing_kind().is_some())
        });
        ended.map(|string| ts(string.start))
    }

    /// Whether something wrong at `range` is what the string left open before the cursor swallowed.
    pub(super) fn is_swallowed(&self, range: TextRange) -> bool {
        self.at_broken_string_end()
            && self
                .broken_string
                .is_some_and(|string| usize::from(range.start()) >= string.start)
    }

    /// Whether a string left open in the header before the cursor, a statement's or a
    /// declaration's, swallowed the `{` of its body. From then on that `{` is the token at the
    /// cursor, so only the code that reads the body asks.
    pub(crate) fn at_swallowed_brace(&mut self) -> bool {
        self.offer_brace(Before::Header)
    }

    /// Reads the block whose `{` a string left open swallowed with the `=>` before it, where the
    /// cursor stands after the list item or the pattern that ended with the string: a lambda's,
    /// as in `run("a, () => {`, or an arm's. Returns whether there was one.
    pub(crate) fn eat_swallowed_block(&mut self) -> bool {
        let found = self.offer_brace(Before::Arrow);
        if found {
            stmt::parse_block(self);
        }
        found
    }

    /// How the `if` whose block ended before the cursor goes on, when a string left open in that
    /// block swallowed its `}` and the `else` after it: `if (a) { g("x) } else {`. From then on the
    /// `{` of the next block is the token at the cursor.
    pub(crate) fn at_swallowed_else(&mut self) -> Option<SwallowedElse> {
        [SwallowedElse::Block, SwallowedElse::If]
            .into_iter()
            .find(|&next| self.offer_brace(Before::Else(next)))
    }

    fn offer_brace(&mut self, before: Before) -> bool {
        let depth = self.nest.len();
        let at_end = self.at_broken_string_end() && self.mode == Mode::Code;
        let brace = self.broken_string.as_mut().and_then(|s| s.brace.as_mut());
        let Some(brace) = brace.filter(|b| at_end && b.before == before && b.depth == depth) else {
            return false;
        };
        brace.offered = true;
        self.drop_lookahead();
        true
    }

    /// The `{` swallowed by the string left open before the cursor, as the token at the cursor,
    /// once its owner asked for it.
    pub(super) fn offered_brace(&self) -> Option<CachedLexed> {
        let string = self.broken_string?;
        let brace = string.brace.filter(|brace| brace.offered)?;
        let at_cursor = string.end == self.offset
            && self.mode == Mode::Code
            && self.hole_end.is_none()
            && self.lookahead.is_empty();
        at_cursor.then(|| CachedLexed {
            lexed: Lexed {
                trivia: SmallVec::new(),
                token: Token {
                    kind: SyntaxKind::L_BRACE,
                    len: ts(1),
                    break_before: false,
                },
                errors: SmallVec::new(),
            },
            trivia_start: string.end,
            token_start: brace.at,
            next_offset: string.end,
        })
    }
}

/// The brackets in the text of the string left open last.
#[derive(Debug, Default)]
pub(super) struct SwallowedBrackets {
    /// Where the string starts.
    start: usize,
    /// Where it ends, with its line.
    end: usize,
    /// How many brackets its text opens and doesn't close.
    opened: usize,
    /// The closes in it that close none it opens, the last one first.
    closes: Vec<SwallowedClose>,
    /// Where the last of `closes` ends.
    last_close_end: usize,
    /// How many openings are around the string, once `closes` closed theirs.
    depth: usize,
}

/// A close in the text of a string left open.
#[derive(Debug, Clone, Copy)]
struct SwallowedClose {
    kind: SyntaxKind,
    /// For each kind of close, at its [`place`]: how many closes there are from the end of the text
    /// up to the first one of that kind that stands here or after it, or 0 for none. So a bracket
    /// finds its close in one step, however many of other kinds stand before that.
    nearest: [usize; CLOSES.len()],
}

impl SwallowedBrackets {
    /// Which of the last `left` closes is the first in the text that is a `close`, counted from the
    /// text's end.
    fn nearest(&self, close: SyntaxKind, left: usize) -> Option<usize> {
        let nearest = self.closes.get(left.checked_sub(1)?)?.nearest;
        let after = nearest[place(close)].checked_sub(1);
        after.filter(|_| is_close(close))
    }

    /// Makes these the brackets of the string from `start` to `end` in `text`, inside the openings
    /// `nest`.
    ///
    /// A string that broke inside a hole of this one ends at the same place, and only the text
    /// before it is read then: a line of strings in the holes of others is read once.
    fn extend_to(&mut self, text: &str, start: usize, end: usize, nest: &[Open]) {
        if self.end != end || start > self.start {
            *self = Self {
                start: end,
                end,
                depth: nest.len(),
                ..Self::default()
            };
        }
        let before = &text[start..self.start];
        self.start = start;
        // The closes after `before` that none of its brackets takes: they closed theirs already.
        let mut counted = self.closes.len();
        for (at, c) in before.char_indices().rev() {
            let close = match c {
                // The first of the closes after it closes it.
                '(' | '[' | '{' => {
                    if self.closes.pop().is_none() {
                        self.opened += 1;
                    }
                    counted = counted.min(self.closes.len());
                    continue;
                }
                ')' => SyntaxKind::R_PAREN,
                ']' => SyntaxKind::R_BRACKET,
                '}' => SyntaxKind::R_BRACE,
                _ => continue,
            };
            if self.closes.is_empty() {
                self.last_close_end = start + at + 1;
            }
            let mut nearest = self.closes.last().map_or([0; _], |after| after.nearest);
            nearest[place(close)] = self.closes.len() + 1;
            self.closes.push(SwallowedClose {
                kind: close,
                nearest,
            });
        }
        self.depth = self.depth.min(nest.len());
        for _ in counted..self.closes.len() {
            // Type arguments end with the bracket they're in: the text of `List<"x> a) {` has
            // their `>` too, which is no bracket's.
            let around = nest[..self.depth].iter();
            let args = around
                .rev()
                .take_while(|open| open.nest == Nest::TypeArgs)
                .count();
            self.depth = self.depth.saturating_sub(args + 1);
        }
    }

    /// Whether the string's text ends with the `{` of a block: where that stands, and what stands
    /// before it. A header's `)` may have a clause after it, as in `"a) requires Session {`.
    fn opens_block(&self, text: &str) -> Option<(usize, Before)> {
        // The `{` itself is the one bracket it leaves open.
        if self.opened != 1 {
            return None;
        }
        let before = text[self.start..self.end].trim_end().strip_suffix('{')?;
        let at = self.start + before.len();
        if before.trim_end().ends_with("=>") {
            return Some((at, Before::Arrow));
        }
        let last_close = self.closes.first()?.kind;
        if last_close == SyntaxKind::R_BRACE
            && let Some(next) = SwallowedElse::written_in(text[self.last_close_end..at].trim())
        {
            return Some((at, Before::Else(next)));
        }
        let (_, after_header) = before.rsplit_once(')')?;
        let ends_header = after_header
            .split_whitespace()
            .next()
            .is_none_or(|word| ClauseKeyword::from_text(word).is_some());
        ends_header.then_some((at, Before::Header))
    }
}
