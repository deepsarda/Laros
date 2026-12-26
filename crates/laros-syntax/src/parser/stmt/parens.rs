//! What stands in and after parentheses, read ahead: it tells a header with its block from a call.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::{Mode, range_usize};
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, CodeTokens, code_at, is_left_open, token_at};
use crate::parser::parts::{end_of_short_braces, end_of_short_element};
use crate::parser::tag_starts::TagStarts;

/// How many tokens are read ahead for a `)`, a `{ … }` being one of them: past that, the parentheses
/// are a call's.
const LONGEST_PARENS: usize = 64;

/// The tokens from one of the lookahead on, a closed string being one of them, a `STRING_CLOSE`, and
/// an element one too, a `SLASH_GT`.
///
/// [`Parser::nth`] goes on in code after a tag, so to it a `)` in the element's text is a `)`. Past a
/// string or an element, the tokens are read from where it ends.
#[derive(Debug)]
pub(super) struct TokensAhead {
    next: Next,
    /// Whether a `<` that comes next starts a tag.
    tags: TagStarts,
}

/// Where the next token is read.
#[derive(Debug, Clone, Copy)]
enum Next {
    /// The lookahead token of that number.
    Token(usize),
    /// The first at that byte, or after it.
    At(usize),
}

impl TokensAhead {
    /// The tokens from lookahead token `first` on, the first one in some parentheses.
    pub(super) const fn from(first: usize) -> Self {
        Self {
            next: Next::Token(first),
            tags: TagStarts::after(SyntaxKind::COMMA),
        }
    }

    /// Goes on at byte `end`, where the braces end whose `{` was read last.
    pub(super) fn pass_braces(&mut self, end: usize) {
        self.next = Next::At(end);
        self.tags.pass(SyntaxKind::R_BRACE);
    }

    /// The next token. An element that doesn't end [near](end_of_short_element) is an `EOF`: what
    /// stands behind its `<` can't be told from its text.
    pub(super) fn next(&mut self, p: &mut Parser<'_>) -> Ahead {
        let token = self.read(p);
        self.tags.pass_token(p, token);
        token
    }

    fn read(&mut self, p: &mut Parser<'_>) -> Ahead {
        let token = match self.next {
            Next::Token(n) => {
                let range = p.nth_range(n);
                Ahead {
                    kind: p.nth(n),
                    start: range.start().into(),
                    end: range.end().into(),
                    break_before: p.nth_break_before(n),
                }
            }
            Next::At(at) => token_at(p, Mode::Code, at),
        };
        if matches!(
            token.kind,
            SyntaxKind::STRING_OPEN | SyntaxKind::MULTILINE_STRING_OPEN
        ) {
            let string = code_at(p, token.start);
            if string.kind == SyntaxKind::STRING_CLOSE {
                self.next = Next::At(string.end);
                return Ahead {
                    break_before: token.break_before,
                    ..string
                };
            }
        }
        if token.kind == SyntaxKind::LT && self.tags.starts_tag(p, token.end) {
            let end = end_of_short_element(p, token.start);
            self.next = Next::At(end.unwrap_or(token.end));
            return Ahead {
                kind: end.map_or(SyntaxKind::EOF, |_| SyntaxKind::SLASH_GT),
                end: end.unwrap_or(token.end),
                ..token
            };
        }
        self.next = match self.next {
            Next::Token(n) => Next::Token(n + 1),
            Next::At(_) => Next::At(token.end),
        };
        token
    }
}

/// Whether `token` is the name `word`.
pub(super) fn is_word(p: &Parser<'_>, token: Ahead, word: &str) -> bool {
    token.kind == SyntaxKind::NAME && &p.text()[token.start..token.end] == word
}

/// The token that closes the parentheses around lookahead token `first`, and those after it. The braces
/// of a map or a lambda in them are stepped over, where they're [short](end_of_short_braces), and no
/// block's stand there.
///
/// Past the quote of a string left open, a `)` may still be the one, as in `switch ("x) {`. A `{` there
/// is the string's text, and ends the search.
pub(super) fn close_around(p: &mut Parser<'_>, first: usize) -> Option<(Ahead, TokensAhead)> {
    let mut tokens = TokensAhead::from(first);
    let mut depth = 0usize;
    let mut in_open_string = false;
    for _ in 0..LONGEST_PARENS {
        let token = tokens.next(p);
        match token.kind {
            SyntaxKind::L_PAREN => depth += 1,
            SyntaxKind::R_PAREN if depth == 0 => return Some((token, tokens)),
            SyntaxKind::R_PAREN => depth -= 1,
            // A closed one is a `STRING_CLOSE`.
            SyntaxKind::STRING_OPEN | SyntaxKind::MULTILINE_STRING_OPEN => in_open_string = true,
            SyntaxKind::L_BRACE if !in_open_string => {
                tokens.pass_braces(end_of_short_braces(p, token.start)?);
            }
            SyntaxKind::EOF | SyntaxKind::L_BRACE | SyntaxKind::R_BRACE => return None,
            _ => {}
        }
    }
    None
}

/// The token that closes the parentheses at lookahead token `open`, and those after it.
pub(super) fn close_of(p: &mut Parser<'_>, open: usize) -> Option<(Ahead, TokensAhead)> {
    if p.nth(open) != SyntaxKind::L_PAREN {
        return None;
    }
    close_around(p, open + 1)
}

/// The number of the lookahead token that closes the parentheses at lookahead token `open`. `None` also
/// where an element before it leaves the lookahead without that token.
pub(crate) fn close_of_parens(p: &mut Parser<'_>, open: usize) -> Option<usize> {
    let (close, _) = close_of(p, open)?;
    let n = p.nth_at_offset(close.start);
    (usize::from(p.nth_range(n).start()) == close.start).then_some(n)
}

/// The token after the parentheses at lookahead token `open`.
pub(super) fn next_after(p: &mut Parser<'_>, open: usize) -> Option<Ahead> {
    let (_, mut after) = close_of(p, open)?;
    Some(after.next(p))
}

/// The token after the parentheses at lookahead token `open`, on the `)`'s line.
pub(super) fn after_parens(p: &mut Parser<'_>, open: usize) -> Option<Ahead> {
    next_after(p, open).filter(|after| !after.break_before)
}

/// Whether a string in the parentheses at lookahead token `open` is left open, so that its text up to
/// the line's end holds their `)` and what's after it.
pub(super) fn hold_open_string(p: &mut Parser<'_>, open: usize) -> bool {
    if p.nth(open) != SyntaxKind::L_PAREN {
        return false;
    }
    let mut tokens = TokensAhead::from(open + 1);
    let mut depth = 0usize;
    for _ in 0..LONGEST_PARENS {
        let token = tokens.next(p);
        match token.kind {
            // A closed one is a `STRING_CLOSE`.
            SyntaxKind::STRING_OPEN | SyntaxKind::MULTILINE_STRING_OPEN => return true,
            SyntaxKind::BAD_STRING if is_left_open(&p.text()[token.start..token.end]) => {
                return true;
            }
            SyntaxKind::L_PAREN => depth += 1,
            SyntaxKind::R_PAREN if depth > 0 => depth -= 1,
            SyntaxKind::R_PAREN | SyntaxKind::EOF => return false,
            _ => {}
        }
    }
    false
}

/// Whether `( … ) {` stands at lookahead token `open`, with the `{` on the `)`'s line.
pub(super) fn parens_then_brace(p: &mut Parser<'_>, open: usize) -> bool {
    after_parens(p, open).is_some_and(|after| after.kind == SyntaxKind::L_BRACE)
}

/// What the parentheses after byte `at` hold, when a `{` follows them, which may stand on the lines
/// below. They're read as code: the condition may hold a `)` in a string or in an element.
pub(crate) fn parens_before_block(p: &mut Parser<'_>, at: usize) -> Option<TextRange> {
    /// How far the `)` is looked for, in bytes. What stands here may be text, where a `(` or a `/*`
    /// is never closed, so without an end each such word would read the rest of the file again.
    const LONGEST_HEADER: usize = 1_000;
    let text = p.text();
    let end = text.floor_char_boundary(at + LONGEST_HEADER);
    let mut code = CodeTokens::within(at, end);
    let mut tags = TagStarts::default();
    let open = code.next_or_element(p, &mut tags);
    if open.kind != SyntaxKind::L_PAREN {
        return None;
    }
    let mut depth = 1_usize;
    let close = loop {
        let token = code.next_or_element(p, &mut tags);
        match token.kind {
            SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::AT_BRACE => depth += 1,
            SyntaxKind::R_PAREN if depth == 1 => break token,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE if depth > 1 => {
                depth -= 1;
            }
            SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE | SyntaxKind::EOF => return None,
            _ => {}
        }
    };
    if code.next(p).kind != SyntaxKind::L_BRACE {
        return None;
    }
    let inside = &text[open.end..close.start];
    let start = open.end + (inside.len() - inside.trim_start().len());
    Some(range_usize(start, start + inside.trim().len()))
}
