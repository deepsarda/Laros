//! Code read ahead of the cursor, or behind it, to tell what text that's already broken was meant
//! to be. Nothing here writes an event or moves the cursor. Code that is right is read only where an
//! `@{ }` starts with a type's name and `<`, and in a quoted value of several lines: the grammar's
//! own lookahead is [`Parser::nth`].
//!
//! **It ends where the cursor's own text does**: in a one-line hole, with the hole's line
//! ([`Parser::lex_text`]).

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::lexer::{
    Lexed, Mode, closes_refused_string, from_its_quote, is_address, starts_tag_in_code,
};
use crate::parser::closes::continues_value;
use crate::parser::cursor::Step;
use crate::parser::tag_starts::TagStarts;
use crate::parser::{CodeFrom, Parser};

/// A token read ahead, and its place.
#[derive(Debug, Clone, Copy)]
pub(super) struct Ahead {
    pub(super) kind: SyntaxKind,
    pub(super) start: usize,
    pub(super) end: usize,
    /// Whether a line break stands before it.
    pub(super) break_before: bool,
}

impl Ahead {
    /// Whether this token, after one of kind `before`, is on a new line that goes on with nothing
    /// before it. No line starts with a `?` or a `:`, so those go on with what's there.
    pub(super) fn starts_another(self, before: SyntaxKind) -> bool {
        self.break_before
            && before.can_end_statement()
            && !continues_value(self.kind, true)
            && !matches!(self.kind, SyntaxKind::COLON | SyntaxKind::QUESTION)
    }
}

/// The first token at or after byte `at`, read in `mode`.
pub(super) fn token_at(p: &Parser<'_>, mode: Mode, at: usize) -> Ahead {
    token_before(p, mode, at, None)
}

/// [`token_at`], when the text ends at byte `end` at the latest.
pub(super) fn token_before(p: &Parser<'_>, mode: Mode, at: usize, end: Option<usize>) -> Ahead {
    p.count_step(Step::Look);
    place(&p.lex_text(mode, at, end), at)
}

/// The token of `lexed`, read at byte `at`. Every scan ends at `EOF` or goes on from the token's
/// end, so one with no text is the end too, whatever its kind: a scan always moves on or stops.
fn place(lexed: &Lexed, at: usize) -> Ahead {
    let trivia: usize = lexed.trivia.iter().map(|t| usize::from(t.len)).sum();
    let start = at + trivia;
    let len = usize::from(lexed.token.len);
    debug_assert!(
        len > 0 || lexed.token.kind == SyntaxKind::EOF,
        "only the end has no text"
    );
    Ahead {
        kind: if len == 0 {
            SyntaxKind::EOF
        } else {
            lexed.token.kind
        },
        start,
        end: start + len,
        break_before: lexed.token.break_before,
    }
}

/// Code read token by token from a byte on, through the holes of its strings: the code in a hole
/// comes too, from the `@{` through its `}`, and a string's text doesn't. One [left
/// open](Parser::end_of_hole_left_open) has a `}` with no text after its value.
#[derive(Debug)]
pub(super) struct CodeTokens {
    /// The byte offset it's read up to.
    pub(super) at: usize,
    /// Where the code before the last token ends, with a string that stands there.
    before: usize,
    /// Where it ends at the latest, when that's before the text does.
    end: Option<usize>,
    /// The strings and the holes open there, innermost last.
    open: Vec<StringPart>,
}

/// What a reading of a string is inside.
#[derive(Debug, Clone, Copy)]
enum StringPart {
    /// Its text, by its lexer mode.
    Text(Mode),
    /// A hole's code, that many `braces` deep, and where one left open ends.
    Hole { braces: usize, end: Option<usize> },
}

impl StringPart {
    /// The hole whose code starts at byte `code`, in a string read in `mode`.
    fn hole(p: &Parser<'_>, code: usize, mode: Mode) -> Self {
        Self::Hole {
            braces: 0,
            end: p.end_of_hole_left_open(code, mode),
        }
    }
}

impl CodeTokens {
    /// The code from byte `at` on, as far as the text is read from the cursor.
    pub(super) const fn from(at: usize) -> Self {
        Self {
            at,
            before: at,
            end: None,
            open: Vec::new(),
        }
    }

    /// The code from byte `at` to byte `end`, or as far as [`Self::from`] goes.
    pub(super) const fn within(at: usize, end: usize) -> Self {
        Self {
            at,
            before: at,
            end: Some(end),
            open: Vec::new(),
        }
    }

    /// The next token of code: `EOF` once the text ends.
    pub(super) fn next(&mut self, p: &Parser<'_>) -> Ahead {
        loop {
            let (mode, hole_end) = match self.open.last() {
                Some(StringPart::Text(mode)) => (*mode, None),
                Some(StringPart::Hole { end, .. }) => (Mode::Code, *end),
                None => (Mode::Code, None),
            };
            let hole_end = hole_end.filter(|&at| self.end.is_none_or(|end| at < end));
            let token = token_before(p, mode, self.at, hole_end.or(self.end));
            self.before = self.at;
            if let Some(at) = hole_end.filter(|_| token.kind == SyntaxKind::EOF) {
                self.open.pop();
                self.at = at;
                return Ahead {
                    kind: SyntaxKind::R_BRACE,
                    start: at,
                    end: at,
                    break_before: false,
                };
            }
            self.at = token.end;
            match (self.open.last_mut(), token.kind) {
                (Some(&mut StringPart::Text(mode)), SyntaxKind::AT_BRACE) => {
                    self.open.push(StringPart::hole(p, token.end, mode));
                }
                (Some(StringPart::Text(_)), kind) => {
                    // Its quote, or the end of its line for a string left open.
                    if matches!(
                        kind,
                        SyntaxKind::STRING_CLOSE
                            | SyntaxKind::MULTILINE_STRING_CLOSE
                            | SyntaxKind::EOF
                    ) {
                        self.open.pop();
                    }
                    continue;
                }
                (_, SyntaxKind::STRING_OPEN) => {
                    self.open.push(StringPart::Text(Mode::StringSingle));
                }
                (_, SyntaxKind::MULTILINE_STRING_OPEN) => {
                    self.open.push(StringPart::Text(Mode::StringMulti));
                }
                (Some(StringPart::Hole { braces: 0, .. }), SyntaxKind::R_BRACE) => {
                    self.open.pop();
                }
                (Some(StringPart::Hole { braces, .. }), SyntaxKind::R_BRACE) => *braces -= 1,
                (
                    Some(StringPart::Hole { braces, .. }),
                    SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE,
                ) => *braces += 1,
                _ => {}
            }
            return token;
        }
    }

    /// [`Self::next`], with an element as one token, since what stands in it is no code: a `SLASH_GT`
    /// that ends where the element does. `tags` has read the code up to here, and goes on past the
    /// token. An element with no end in this code is read token by token.
    pub(super) fn next_or_element(&mut self, p: &mut Parser<'_>, tags: &mut TagStarts) -> Ahead {
        let token = self.next(p);
        let Some(end) = self.pass_element(p, token, tags) else {
            tags.pass_token(p, token);
            return token;
        };
        tags.pass(SyntaxKind::SLASH_GT);
        Ahead {
            kind: SyntaxKind::SLASH_GT,
            end,
            ..token
        }
    }

    /// Goes on past the element that `token`, the one read last, starts after what `tags` has read, and
    /// returns where it ends. `None` when it starts none, or one that has no end.
    ///
    /// **In a string's hole, the element has the hole's line and no more**, as when the cursor comes to it.
    /// So a file of lines like `a({ "k": "@{<p ` isn't read to its end for each of them.
    pub(super) fn pass_element(
        &mut self,
        p: &mut Parser<'_>,
        token: Ahead,
        tags: &TagStarts,
    ) -> Option<usize> {
        let ask = |p: &mut Parser<'_>| p.end_of_element_in_code(token, tags);
        let limit = match self.open.last() {
            Some(StringPart::Hole { end, .. }) => {
                let end = end.unwrap_or_else(|| p.end_of_line_at(self.at));
                Some(self.end.map_or(end, |limit| limit.min(end)))
            }
            _ => self.end,
        };
        let end = match limit {
            Some(limit) => p.with_text_to(limit, ask),
            None => ask(p),
        }?;
        self.at = end;
        Some(end)
    }

    /// The kind of the last token there is once one of `kind` is read: a string is read whole.
    pub(super) const fn last_kind(kind: SyntaxKind) -> SyntaxKind {
        match kind {
            SyntaxKind::STRING_OPEN | SyntaxKind::MULTILINE_STRING_OPEN => SyntaxKind::STRING_CLOSE,
            kind => kind,
        }
    }

    /// Whether the token read last is directly followed by one of kind `next`.
    pub(super) fn touches(&self, p: &Parser<'_>, next: SyntaxKind) -> bool {
        let token = token_before(p, Mode::Code, self.at, self.end);
        token.kind == next && token.start == self.at
    }
}

/// Whether what stands at byte `at`, straight after a `<`, makes that a tag's: a name, or the `>`
/// of JSX's `<>`.
pub(super) fn is_tag_after_lt(p: &Parser<'_>, at: usize) -> bool {
    starts_tag_in_code(p.text(), at - "<".len())
}

/// The first token of code at or after byte `at`. A string is one token, with its holes: a
/// `STRING_CLOSE` when it's closed, and a `STRING_OPEN` when it's left open at its line.
pub(super) fn code_at(p: &Parser<'_>, at: usize) -> Ahead {
    let token = token_at(p, Mode::Code, at);
    let mode = match token.kind {
        SyntaxKind::STRING_OPEN => Mode::StringSingle,
        SyntaxKind::MULTILINE_STRING_OPEN => Mode::StringMulti,
        // One in quotes that Laros doesn't use is a token already.
        SyntaxKind::BAD_STRING => {
            let closed = !is_left_open(&p.text()[token.start..token.end]);
            return token.string(token.end, closed);
        }
        _ => return token,
    };
    let (end, closed) = rest_of_string(p, mode, token.end);
    token.string(end, closed)
}

/// Where the value that starts at byte `at` of a header ends: before a `)` or a `]` that closes
/// around it, a brace, a `;`, a `:`, or its line's end. `at` itself for one with a bracket left open
/// there, or longer than a message may need.
///
/// A string is read whole, so the lines of a `"""` one don't end the value. So is an element, and a
/// `{ }` between brackets, which is never a block's. A comment after the value isn't part of it, and may
/// have lines of its own. **So what follows is always code**, never the inside of a string, an element or
/// a comment.
pub(super) fn end_on_line(p: &mut Parser<'_>, at: usize) -> usize {
    /// In bytes, since a string can be one token and hold any text.
    const LONGEST: usize = 256;
    let text = p.text();
    let mut limit = text.len().min(at + LONGEST);
    while !text.is_char_boundary(limit) {
        limit -= 1;
    }
    let mut tokens = CodeTokens::within(at, limit);
    let mut tags = TagStarts::default();
    let mut open = 0usize;
    let mut braces = 0usize;
    loop {
        let token = tokens.next(p);
        if token.kind == SyntaxKind::LT && !token.break_before && tags.starts_tag(p, token.end) {
            if tokens.pass_element(p, token, &tags).is_none() {
                return at;
            }
            tags.pass(SyntaxKind::SLASH_GT);
            continue;
        }
        tags.pass_token(p, token);
        match token.kind {
            _ if token.break_before => break,
            SyntaxKind::AT_BRACE => {
                open += 1;
                braces += 1;
            }
            SyntaxKind::L_BRACE if open > 0 => {
                open += 1;
                braces += 1;
            }
            SyntaxKind::R_BRACE if braces > 0 => {
                open = open.saturating_sub(1);
                braces -= 1;
            }
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => open += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET if open > 0 => open -= 1,
            // The last token may go on after it.
            SyntaxKind::EOF if tokens.before == limit && limit < text.len() => return at,
            // A map's, or a statement's in a lambda.
            SyntaxKind::COLON if open > 0 => {}
            SyntaxKind::SEMI if braces > 0 => {}
            SyntaxKind::EOF
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::R_BRACE
            | SyntaxKind::SEMI
            | SyntaxKind::COLON => break,
            _ => {}
        }
    }
    if open == 0 {
        after_stray_characters(p, tokens.before)
    } else {
        at
    }
}

/// Whether `header`, the code before a `{` or a `:`, ends with a value, so that a block starts there.
/// After an operator, as in `loop x = {`, the `{` is a value's.
pub(super) fn ends_with_value(header: &str) -> bool {
    let is_in_name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':');
    let ends_with_tag = || {
        let tag = header.strip_suffix('>');
        tag.is_some_and(|tag| {
            tag.trim_end_matches(is_in_name).ends_with("</") || tag.ends_with('/')
        })
    };
    header.ends_with(|c: char| c.is_ascii_alphanumeric() || "_)]\"?".contains(c)) || ends_with_tag()
}

/// Where the characters end that follow byte `at` on its line and that no code has, like the `$` of
/// `if a $ {`. They belong to what's before them, which then isn't right as it stands.
fn after_stray_characters(p: &Parser<'_>, at: usize) -> usize {
    p.count_step(Step::Look);
    let mut end = at;
    let mut after = at;
    for piece in &p.lex_text(Mode::Code, at, None).trivia {
        after += usize::from(piece.len);
        match piece.kind {
            SyntaxKind::NEWLINE => break,
            SyntaxKind::ERROR_CHAR => end = after,
            _ => {}
        }
    }
    end
}

impl Ahead {
    /// The string this token starts, which ends at `end`.
    fn string(self, end: usize, closed: bool) -> Self {
        let kind = if closed {
            SyntaxKind::STRING_CLOSE
        } else {
            SyntaxKind::STRING_OPEN
        };
        Self { kind, end, ..self }
    }
}

/// Whether `string`, the text of a `BAD_STRING`, has no quote at its end that closes the one it
/// starts with. An [address](is_address) has none to close.
pub(crate) fn is_left_open(string: &str) -> bool {
    if is_address(string) {
        return false;
    }
    let mut inside = from_its_quote(string).chars();
    let (Some(open), Some(last)) = (inside.next(), inside.next_back()) else {
        return true;
    };
    let escapes = inside.rev().take_while(|&c| c == '\\').count();
    let escapable = matches!(open, '\'' | '`');
    !closes_refused_string(open, last) || (escapable && escapes % 2 == 1)
}

/// Where the strings end that stand in a hole of another one, by where the text of each starts, and whether
/// its quote ends it. All of them are found when the outermost is read, so with strings nested on one line,
/// none is read again for each one around it.
#[derive(Debug, Default)]
pub(in crate::parser) struct NestedStrings(RefCell<BTreeMap<CodeFrom, (usize, bool)>>);

/// Where a string ends whose text goes on at byte `at`, read in `mode`, and whether its quote
/// ends it. A one-line string ends at its line, and so does one a hole of which ends there.
pub(super) fn rest_of_string(p: &Parser<'_>, mode: Mode, at: usize) -> (usize, bool) {
    let known = p.nested_strings.0.borrow().get(&p.code_from(at)).copied();
    known.unwrap_or_else(|| {
        // The strings open, innermost last, by where the text of each starts.
        let mut open = vec![at];
        let end = read_string(p, mode, at, &mut open);
        // One left open leaves those around it open as well.
        let nested = open.into_iter().skip(1);
        let nested = nested.map(|text| (p.code_from(text), end));
        p.nested_strings.0.borrow_mut().extend(nested);
        end
    })
}

/// [`rest_of_string`], which keeps in `open` the strings that aren't closed yet. Those in the string that
/// are closed are kept for good.
fn read_string(p: &Parser<'_>, mode: Mode, at: usize, open: &mut Vec<usize>) -> (usize, bool) {
    let mut parts = vec![StringPart::Text(mode)];
    let mut at = at;
    while let Some(part) = parts.last_mut() {
        match part {
            StringPart::Text(mode) => {
                let token = token_at(p, *mode, at);
                match token.kind {
                    SyntaxKind::AT_BRACE => match p.end_of_hole_left_open(token.end, *mode) {
                        Some(end) => {
                            at = end;
                            continue;
                        }
                        None => {
                            let hole = StringPart::hole(p, token.end, *mode);
                            parts.push(hole);
                        }
                    },
                    SyntaxKind::STRING_CLOSE | SyntaxKind::MULTILINE_STRING_CLOSE => {
                        parts.pop();
                        if let Some(text) = open.pop().filter(|_| !open.is_empty()) {
                            let mut nested = p.nested_strings.0.borrow_mut();
                            nested.insert(p.code_from(text), (token.end, true));
                        }
                    }
                    SyntaxKind::EOF => return (at, false),
                    _ => {}
                }
                at = token.end;
            }
            StringPart::Hole { braces: depth, .. } => {
                // Read to its line's end, as the parser reads it: a comment left open in it would
                // be read to the end of the file otherwise.
                let line_end = p.end_of_line_at(at);
                let token = token_before(p, Mode::Code, at, Some(line_end));
                if token.kind == SyntaxKind::EOF {
                    // The hole ends at its line, and a `"""` string goes on after it.
                    parts.pop();
                    if matches!(parts.last(), Some(StringPart::Text(Mode::StringMulti))) {
                        continue;
                    }
                    return (at, false);
                }
                match token.kind {
                    SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => *depth += 1,
                    SyntaxKind::R_BRACE if *depth > 0 => *depth -= 1,
                    SyntaxKind::R_BRACE => {
                        parts.pop();
                    }
                    SyntaxKind::STRING_OPEN => {
                        parts.push(StringPart::Text(Mode::StringSingle));
                        open.push(token.end);
                    }
                    SyntaxKind::MULTILINE_STRING_OPEN => {
                        parts.push(StringPart::Text(Mode::StringMulti));
                        open.push(token.end);
                    }
                    _ => {}
                }
                at = token.end;
            }
        }
    }
    (at, true)
}
