//! A hole left open in a text that goes on to its quote: `title="a @{x">`, `"hi ${first ${last}"`
//! (Compiler → 10. The front end → The parser → Recovery, rule 3).
//!
//! **The hole ends where its [value](super::hole_value) does**, with its one error, and what follows is the
//! text around it again, up to the quote: a word, a `;`, another hole. None of it is read as code.
//!
//! **No string starts right after a finished value**, nor after something that no value goes on with. So in
//! a hole that its line doesn't close, the first `"` there ends the text. Only a tagged string stands there,
//! straight after a name, and what follows its quote tells it: another word, and not what may stand after
//! the text. After an operator, a `(` or a `,`, a `"` does start a string, unless no other closes it. Of the
//! three in `"@{name ?? """`, the last ends the text, unless a `"""` string starts there that's closed [in
//! the hole](super::string_below), which goes on over several lines then.
//!
//! **A hole that's closed on its line reads as it's written**, whatever a quote in it looks like: where one
//! ends the text is a guess, and it only counts once the line ends without the `}`. An element's text is no
//! code, so past one nothing tells whether the `}` comes, and the hole reads as it's written too.
//!
//! **A `}` may be another one's**, as in `{ a: "x ${f("y ${b")} z", c: "d" }`. Where a string is open at the
//! line's end once the hole in it is read as closed, and the holes around it close when it's left open, it's
//! left open. A line is read again for that a few times only.
//!
//! One reading of a line answers for each hole it comes to, those in its strings too, so a line of many
//! holes isn't read again for each.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, is_left_open, token_before};
use crate::parser::markup::may_end_quoted_value;
use crate::parser::tag_starts::TagStarts;

use super::hole_value::{HoleValue, NextToken};
use super::string_below::NextQuotes;

/// A hole, by where its code starts and where the text ends that it was read in.
type Hole = (usize, usize);

/// How often a line may be read [again](Parser::holes_from): each time may take all of the line.
const MOST_READ_AGAIN: usize = 8;

/// How a hole ends that no `}` closes on its line.
#[derive(Debug, Clone, Copy)]
enum Cut {
    /// It's left open before its text's quote, and its value ends at this byte.
    After(usize),
    /// Its `}` is at this byte, [on a line below](super::string_below).
    Below(usize),
}

/// What was found of the holes read so far.
#[derive(Debug, Default)]
pub(super) struct LeftOpenHoles {
    /// How each ends: `None` for one that's closed on its line, or that ends with it.
    ends: RefCell<BTreeMap<Hole, Option<Cut>>>,
    /// The line that was read again last, by its end, and how often it was.
    read_again: Cell<(usize, usize)>,
    pub(super) next_quotes: NextQuotes,
}

impl LeftOpenHoles {
    /// Whether the line that ends at byte `line_end` may be read again, which is counted then.
    fn may_read_again(&self, line_end: usize) -> bool {
        let (line, times) = self.read_again.get();
        let times = if line == line_end { times + 1 } else { 1 };
        self.read_again.set((line_end, times));
        times <= MOST_READ_AGAIN
    }
}

/// Code up to its `}`, that of a hole or of a `{` in one.
#[derive(Debug, Clone, Copy)]
struct CodePart {
    start: usize,
    /// The text around it is a quoted value in a tag, and not a string.
    in_tag: bool,
    /// What it holds, if it's a hole.
    value: Option<HoleValue>,
    /// Where it ends, if it's left open: the quote that ends its text was found.
    end: Option<usize>,
    /// The same, where that quote may close a tagged string: right only when no other is found.
    likely_end: Option<usize>,
    /// The quote that `end` was found by, where the line may be read again with the text ended there.
    quote: Option<usize>,
}

/// What the reading of a line is inside.
#[derive(Debug, Clone, Copy)]
enum Part {
    Code(CodePart),
    /// A string's text, by its lexer mode.
    Text {
        mode: Mode,
        opening: Opening,
    },
}

/// How a string was opened in code.
#[derive(Debug, Clone, Copy)]
struct Opening {
    quote: usize,
    /// Where the token before it ends.
    last_end: usize,
    /// It stands where only a tagged string may start.
    after_value: bool,
}

impl Part {
    /// Whether it's the code of a hole, and not that of a `{` in one.
    const fn is_hole(self) -> bool {
        matches!(self, Self::Code(CodePart { value: Some(_), .. }))
    }

    const fn mode(self) -> Mode {
        match self {
            Self::Code(_) => Mode::Code,
            Self::Text { mode, .. } => mode,
        }
    }
}

/// What one reading of a line found.
struct Found {
    /// The holes whose end was found.
    ended: Vec<(Hole, Option<Cut>)>,
    /// Whether the first hole is closed.
    is_closed: bool,
    /// Whether the quote was found that ends the first hole's text.
    has_quote: bool,
    /// The first quote that may end the string of a hole further on, if a string is open where the line
    /// ends.
    doubted: Option<usize>,
}

/// A line read from a hole's code on.
struct Reading<'p, 'a, 'q> {
    parser: &'p Parser<'a>,
    /// Where the line ends.
    end: usize,
    at: usize,
    /// What it's inside, innermost last. The hole's own code is the first.
    parts: Vec<Part>,
    /// What the code read tells of a value that could start next.
    tags: TagStarts,
    /// Where the last string ends that was read.
    strings_end: usize,
    /// Whether the code comes to an element, which ends the reading.
    has_element: bool,
    /// The quotes taken for the ends of their strings, whatever comes after them.
    ends_text: &'q [usize],
    /// The first other quote that may end the string of a hole further on.
    doubted: Option<usize>,
    /// The holes whose end was found.
    ended: Vec<(Hole, Option<Cut>)>,
}

impl Parser<'_> {
    /// Where the one-line hole whose code starts at byte `code` ends, when it's left open and its text
    /// goes on to a quote on the line: after its value. `None` for one that's closed, or that ends with
    /// its line. `around` is the lexer mode of its text.
    pub(in crate::parser) fn end_of_hole_left_open(
        &self,
        code: usize,
        around: Mode,
    ) -> Option<usize> {
        match self.cut_of_hole(code, around)? {
            Cut::After(end) => Some(end),
            Cut::Below(_) => None,
        }
    }

    /// Where the `}` stands of the one-line hole whose code starts at byte `code`, when that's on a line
    /// below, after a `"""` string. `around` is the lexer mode of its text.
    pub(in crate::parser) fn close_of_hole_below(
        &self,
        code: usize,
        around: Mode,
    ) -> Option<usize> {
        match self.cut_of_hole(code, around)? {
            Cut::Below(close) => Some(close),
            Cut::After(_) => None,
        }
    }

    fn cut_of_hole(&self, code: usize, around: Mode) -> Option<Cut> {
        let end = self.end_of_line_at(code).min(self.text_end());
        if closes_at_once(&self.text()[code.min(end)..end]) {
            return None;
        }
        let ends = &self.left_open_holes.ends;
        let known = ends.borrow().get(&(code, end)).copied();
        known.unwrap_or_else(|| {
            let ended = self.holes_from(code, end, around);
            let mut known = ends.borrow_mut();
            known.extend(ended);
            known.get(&(code, end)).copied().flatten()
        })
    }

    /// What's found of the hole whose code starts at byte `code`, and of those further on in it, on a
    /// line read up to byte `end`. Where that leaves a string open at the line's end, and a hole in a string
    /// has a quote that may end it, the line is read again with that hole left open, and so on. It's right
    /// if that closes the first hole, or else if it's the first to find a quote for it.
    fn holes_from(&self, code: usize, end: usize, around: Mode) -> Vec<(Hole, Option<Cut>)> {
        // What tells is the text itself, not the hole's sign, which may be the other text's (`S193`).
        let in_tag = !matches!(around, Mode::StringSingle | Mode::StringMulti);
        let line_end = self.end_of_line_at(code);
        let read =
            |ends_text: &[usize]| Reading::of_hole(self, code, end, in_tag, ends_text).finish();
        let mut found = read(&[]);
        let mut quotes = Vec::new();
        let mut doubted = found.doubted;
        while let Some(quote) = doubted
            && self.left_open_holes.may_read_again(line_end)
        {
            quotes.push(quote);
            let other = read(&quotes);
            doubted = other.doubted;
            if other.is_closed {
                return other.ended;
            }
            if !found.has_quote && other.has_quote {
                found = other;
            }
        }
        found.ended
    }
}

/// Whether the `}` that closes a hole comes in its `code` before anything that may hold a `}` or a
/// quote, as in most.
fn closes_at_once(code: &str) -> bool {
    let first = code.find(['}', '{', '"', '\'', '`', '<', '/']);
    first.is_some_and(|at| code[at..].starts_with('}'))
}

impl<'p, 'a, 'q> Reading<'p, 'a, 'q> {
    fn of_hole(
        parser: &'p Parser<'a>,
        code: usize,
        end: usize,
        in_tag: bool,
        ends_text: &'q [usize],
    ) -> Self {
        let mut reading = Self {
            parser,
            end,
            at: code,
            parts: Vec::new(),
            tags: TagStarts::after(SyntaxKind::AT_BRACE),
            strings_end: code,
            has_element: false,
            ends_text,
            doubted: None,
            ended: Vec::new(),
        };
        reading.open_code(code, in_tag, true);
        reading
    }

    /// Reads on until the first part is closed or the line ends, and gives back what was found of each
    /// hole and each `{` on the way. A `${` that's read as code is one too.
    fn finish(mut self) -> Found {
        let mut leaves_string_open = false;
        while let Some(&part) = self.parts.last() {
            let token = token_before(self.parser, part.mode(), self.at, Some(self.end));
            if token.kind == SyntaxKind::EOF {
                leaves_string_open = self.has_open_string();
                self.end_line();
                break;
            }
            if let Some(close) = self.close_below(token) {
                self.leave_hole_below(close);
                leaves_string_open = self.has_open_string();
                break;
            }
            let goes_on = match part {
                Part::Code(_) => self.read_code(token),
                Part::Text { opening, .. } => {
                    self.read_text(token, opening);
                    true
                }
            };
            if !goes_on {
                break;
            }
            self.at = token.end;
        }
        let is_closed = self.parts.is_empty();
        let mut has_quote = false;
        while let Some(part) = self.parts.pop() {
            if let Part::Code(code) = part {
                has_quote = self.end_code(code);
                self.doubt(code);
            }
        }
        Found {
            ended: self.ended,
            is_closed,
            has_quote,
            doubted: self.doubted.filter(|_| leaves_string_open),
        }
    }

    /// Whether the reading is in a string.
    fn has_open_string(&self) -> bool {
        let is_text = |part: &Part| matches!(part, Part::Text { .. });
        self.parts.iter().any(is_text)
    }

    /// Where the `}` stands, on a line below, of the hole whose code the reading is in, if `token` starts a
    /// `"""` string there that's closed before it.
    fn close_below(&self, token: Ahead) -> Option<usize> {
        if token.kind != SyntaxKind::MULTILINE_STRING_OPEN {
            return None;
        }
        let code = self.parts.iter().rev();
        let braces = code.take_while(|part| !part.is_hole()).count();
        self.parser.close_after_string(token.end, braces)
    }

    /// Goes out of the hole whose code the reading is in, which is closed at byte `close`, on a line below,
    /// and out of the string that holds it.
    fn leave_hole_below(&mut self, close: usize) {
        while let Some(Part::Code(code)) = self.parts.pop() {
            let is_hole = code.value.is_some();
            let cut = is_hole.then_some(Cut::Below(close));
            self.ended.push(((code.start, self.end), cut));
            if is_hole {
                break;
            }
        }
        self.parts.pop_if(|part| matches!(part, Part::Text { .. }));
    }

    /// Records what was found of `code`, which no `}` closes and which was taken out of the parts. Returns
    /// whether the quote was found that ends its text.
    fn end_code(&mut self, code: CodePart) -> bool {
        let end = code.end.or(code.likely_end).filter(|_| !self.has_element);
        self.ended
            .push(((code.start, self.end), end.map(Cut::After)));
        end.is_some()
    }

    /// Notes the quote that may end the one-line string around `code`, which was taken out of the parts.
    fn doubt(&mut self, code: CodePart) {
        if matches!(self.parts.last(), Some(part) if part.mode() == Mode::StringSingle) {
            let quotes = self.doubted.into_iter().chain(code.quote);
            self.doubted = quotes.min();
        }
    }

    /// Goes on past `token`, of the text of the string opened by `opening`.
    fn read_text(&mut self, token: Ahead, opening: Opening) {
        match token.kind {
            SyntaxKind::DOLLAR_L_BRACE => self.open_code(token.end, false, true),
            SyntaxKind::STRING_CLOSE | SyntaxKind::MULTILINE_STRING_CLOSE => {
                self.parts.pop();
                if opening.after_value && self.text_may_end_at(token.start) {
                    for code in self.code_around() {
                        if code.likely_end.is_some() {
                            break;
                        }
                        code.likely_end = Some(token.start);
                    }
                }
                self.pass_string(token.end, SyntaxKind::STRING_CLOSE);
            }
            _ => {}
        }
    }

    /// Goes on past `token`, of code, and returns whether the line can be read on after it.
    fn read_code(&mut self, token: Ahead) -> bool {
        let text = self.parser.text();
        // After a `?` with a space behind it, as in JavaScript's `a ? "b" : "c"`, another value comes.
        let at_question = self.tags.last() == SyntaxKind::QUESTION && token.start > self.at;
        let after_value = !self.tags.at_value() && !at_question;
        let is_text = after_value || self.is_broken();
        match token.kind {
            SyntaxKind::STRING_OPEN | SyntaxKind::MULTILINE_STRING_OPEN => {
                let (mode, read, quote) = if token.kind == SyntaxKind::STRING_OPEN {
                    (Mode::StringSingle, self.at, token.start)
                } else {
                    // An empty string, and then the quote that may end the text.
                    let last = token.end - '"'.len_utf8();
                    self.strings_end = last;
                    (Mode::StringMulti, last, last)
                };
                let opening = Opening {
                    quote: token.start,
                    last_end: self.at,
                    after_value: is_text && mode == Mode::StringSingle,
                };
                if self.ends_text.contains(&quote) {
                    self.note_quote(read, None);
                    self.end_text(token);
                    return true;
                }
                // In `"${name ?? """}"` a quote is too many, and the hole is closed behind it.
                let is_extra = self.parts.len() == 1 && text[token.end..].starts_with("}\"");
                let may_end_text = match mode {
                    Mode::StringMulti => !is_extra,
                    _ => opening.after_value,
                };
                if may_end_text && self.text_may_end_at(quote) {
                    self.note_quote(read, Some(quote));
                }
                self.parts.push(Part::Text { mode, opening });
            }
            SyntaxKind::BAD_STRING if is_text => {
                // The `'` of `"@{name's page"` is the text's.
                let rest = &text[token.start..self.end];
                let next = rest.find(['"', '{', '}']);
                if next.is_some_and(|next| !rest[next..].starts_with('}')) {
                    self.pass(token, after_value, false);
                    self.note_quote(self.at, None);
                }
                return false;
            }
            // The rest of the line is that string's.
            SyntaxKind::BAD_STRING if is_left_open(&text[token.start..token.end]) => return false,
            SyntaxKind::BAD_STRING => self.pass_string(token.end, SyntaxKind::BAD_STRING),
            SyntaxKind::LT if self.tags.starts_with(self.parser, token) => {
                self.has_element = true;
                return false;
            }
            SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => {
                let is_hole =
                    token.kind == SyntaxKind::AT_BRACE || text[..token.start].ends_with('$');
                self.pass(token, after_value, is_hole);
                let in_tag = self.code().is_some_and(|code| code.in_tag);
                self.open_code(token.end, in_tag, is_hole);
            }
            SyntaxKind::R_BRACE => {
                if let Some(Part::Code(code)) = self.parts.pop() {
                    self.ended.push(((code.start, self.end), None));
                    self.doubt(code);
                }
                self.tags.pass(SyntaxKind::R_BRACE);
            }
            kind => {
                self.pass(token, after_value, false);
                self.tags.pass(match kind {
                    // The name is a value, whatever quote touches it.
                    SyntaxKind::TAGGED_STRING_NAME => SyntaxKind::NAME,
                    kind => kind,
                });
            }
        }
        true
    }

    /// Ends the reading with its line. The last string, which no quote closes there, has the quote of the
    /// text around the code it's in, unless the hole is closed after it: in `"@{f(") }`, the string's is
    /// missing.
    fn end_line(&mut self) {
        let Some(&Part::Text { opening, .. }) = self.parts.last() else {
            return;
        };
        self.parts.pop();
        let rest = &self.parser.text()[opening.quote..self.end];
        if opening.after_value || (self.text_may_end_at(opening.quote) && !rest.contains('}')) {
            self.note_quote(opening.last_end, Some(opening.quote));
        }
    }

    /// Ends the string around the code with its quote, the `token`, and so all that's open in it.
    fn end_text(&mut self, token: Ahead) {
        while let Some(part) = self.parts.pop() {
            match part {
                Part::Code(code) => _ = self.end_code(code),
                Part::Text { .. } => break,
            }
        }
        self.pass_string(token.end, SyntaxKind::STRING_CLOSE);
    }

    fn open_code(&mut self, start: usize, in_tag: bool, is_hole: bool) {
        self.parts.push(Part::Code(CodePart {
            start,
            in_tag,
            value: is_hole.then(HoleValue::default),
            end: None,
            likely_end: None,
            quote: None,
        }));
        self.tags.pass(SyntaxKind::L_BRACE);
    }

    /// The code the reading is in.
    fn code(&self) -> Option<&CodePart> {
        match self.parts.last() {
            Some(Part::Code(code)) => Some(code),
            _ => None,
        }
    }

    /// Whether the hole whose code the reading is in holds something that no value goes on with.
    fn is_broken(&self) -> bool {
        let value = self.code().and_then(|code| code.value.as_ref());
        value.is_some_and(|value| value.is_broken(self.strings_end))
    }

    /// Goes on past `token`, no string, in the value of the hole whose code it's in.
    fn pass(&mut self, token: Ahead, after_value: bool, opens_hole: bool) {
        let rest = &self.parser.text()[token.end..];
        let next = NextToken {
            kind: token.kind,
            start: token.start,
            last_end: self.at,
            after_value,
            opens_hole,
            before_name: rest.starts_with(|c: char| c.is_alphabetic() || c == '_'),
        };
        if let Some(Part::Code(code)) = self.parts.last_mut()
            && let Some(value) = &mut code.value
        {
            value.pass(next, self.strings_end);
        }
    }

    /// Goes on past a string that ends at byte `end` with a token of kind `last`.
    fn pass_string(&mut self, end: usize, last: SyntaxKind) {
        self.strings_end = end;
        self.tags.pass(last);
    }

    /// Whether the text around the code may end with the quote at byte `quote`, by what follows it.
    fn text_may_end_at(&self, quote: usize) -> bool {
        let rest = &self.parser.text()[quote + 1..];
        if self.code().is_some_and(|code| code.in_tag) {
            may_end_quoted_value(rest)
        } else {
            !rest.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '"'))
        }
    }

    /// Records that the quote was found which ends the text around the code, read up to byte `read`. It's
    /// at byte `quote`, where the line may be read again with that text ended.
    fn note_quote(&mut self, read: usize, quote: Option<usize>) {
        let strings = self.strings_end;
        for code in self.code_around() {
            // Whatever has one already, all around it has too.
            if code.end.is_some() {
                break;
            }
            let value = code.value.as_ref();
            code.end = Some(value.map_or(read, |value| value.end(strings, read)));
            code.quote = quote;
        }
    }

    /// The code the reading is in, and the code around that, up to the string they're in.
    fn code_around(&mut self) -> impl Iterator<Item = &mut CodePart> {
        self.parts.iter_mut().rev().map_while(|part| match part {
            Part::Code(code) => Some(code),
            Part::Text { .. } => None,
        })
    }
}
