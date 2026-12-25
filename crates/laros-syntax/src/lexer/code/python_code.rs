//! Which of Python's expressions Laros reads the same way, so that `laros fix` may copy the code of
//! an `f'{…}'` into an `"@{…}"` (Language specification → Lexical structure → Literals → Strings,
//! rule 1).
//!
//! It lists what's the same, over Laros's own tokens, and anything else is for the reader to
//! rewrite: `a // b` starts a comment, `a < b < c` compares two pairs in Python, and `items[-1]` is
//! the last item there.

use crate::SyntaxKind;
use crate::lexer::code::scan::lex_code;
use crate::lexer::{Src, Token};

/// Whether Laros reads the Python expression that is `src`'s whole text the same way: names,
/// members, calls and numbers, `+ - * /` between them, round brackets around one of them, and an
/// item by a name or a whole number.
pub(super) fn reads_alike(src: Src<'_>) -> bool {
    // What a string holds isn't looked at, so no string is read in here.
    !src.text.contains(['"', '\'', '`']) && Reader { src, offset: 0 }.reads_whole_text().is_some()
}

/// A round bracket left open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Open {
    /// A call's, whose arguments a `,` parts.
    Call,
    /// One around a value. A `,` in it would make a tuple.
    Group,
}

/// What may stand at the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// A value, or a `-` and then one.
    Value,
    /// The value after its `-`.
    Negated,
    /// What goes on with a name, a call or a `)`, or follows it.
    AfterValue,
    /// What follows a number, which has no members, arguments or items.
    AfterNumber,
}

/// Python's code, read a token at a time. Each step is `None` at what isn't on the list.
struct Reader<'a> {
    src: Src<'a>,
    offset: usize,
}

impl<'a> Reader<'a> {
    /// Reads up to the text's end. Every turn takes a token.
    fn reads_whole_text(&mut self) -> Option<()> {
        let mut open = Vec::new();
        let mut place = Place::Value;
        loop {
            let (kind, text) = self.next()?;
            place = match (place, kind) {
                (Place::Value, SyntaxKind::MINUS) => Place::Negated,
                (Place::Value | Place::Negated, SyntaxKind::L_PAREN) => {
                    open.push(Open::Group);
                    Place::Value
                }
                (Place::Value | Place::Negated, SyntaxKind::NUMBER) if is_exact(text) => {
                    Place::AfterNumber
                }
                (Place::Value | Place::Negated, _) if is_variable(kind, text) => Place::AfterValue,

                (Place::AfterValue, SyntaxKind::DOT) => {
                    let (kind, name) = self.next()?;
                    // Any word is a name after a `.`, a keyword too.
                    let is_name = SyntaxKind::from_keyword(name) == kind;
                    is_name.then_some(Place::AfterValue)?
                }
                (Place::AfterValue, SyntaxKind::L_BRACKET) => {
                    let (kind, index) = self.next()?;
                    let is_whole = index.bytes().all(|b| b.is_ascii_digit() || b == b'_');
                    let is_alike = is_variable(kind, index)
                        || (kind == SyntaxKind::NUMBER && is_whole && is_exact(index));
                    let (close, _) = self.next()?;
                    (is_alike && close == SyntaxKind::R_BRACKET).then_some(Place::AfterValue)?
                }
                (Place::AfterValue, SyntaxKind::L_PAREN) => {
                    if self.takes(SyntaxKind::R_PAREN) {
                        Place::AfterValue
                    } else {
                        open.push(Open::Call);
                        Place::Value
                    }
                }

                (Place::AfterValue | Place::AfterNumber, SyntaxKind::R_PAREN) => {
                    open.pop()?;
                    Place::AfterValue
                }
                (Place::AfterValue | Place::AfterNumber, SyntaxKind::COMMA)
                    if open.last() == Some(&Open::Call) =>
                {
                    Place::Value
                }
                (
                    Place::AfterValue | Place::AfterNumber,
                    SyntaxKind::PLUS | SyntaxKind::MINUS | SyntaxKind::STAR | SyntaxKind::SLASH,
                ) => Place::Value,
                (Place::AfterValue | Place::AfterNumber, SyntaxKind::EOF) => {
                    return open.is_empty().then_some(());
                }
                _ => return None,
            };
        }
    }

    /// Takes the next token. One with an error is on no list, and neither is a comment before it.
    fn next(&mut self) -> Option<(SyntaxKind, &'a str)> {
        let lexed = lex_code(self.src, self.offset);
        let has_only_blanks = lexed
            .trivia
            .iter()
            .all(|piece| piece.kind == SyntaxKind::WHITESPACE);
        if !lexed.errors.is_empty() || !has_only_blanks {
            return None;
        }
        let end = self.offset + usize::from(lexed.total_len());
        let Token { kind, len, .. } = lexed.token;
        self.offset = end;
        Some((kind, &self.src.text[end - usize::from(len)..end]))
    }

    /// Takes the next token if it's of `kind`.
    fn takes(&mut self, kind: SyntaxKind) -> bool {
        let before = self.offset;
        let is_there = self.next().is_some_and(|(next, _)| next == kind);
        if !is_there {
            self.offset = before;
        }
        is_there
    }
}

/// Whether the word `text`, of `kind`, is the name of a variable or a function in both languages.
/// `not` and `yield` are operators in Python, and look like a call's name before a `(`.
fn is_variable(kind: SyntaxKind, text: &str) -> bool {
    kind == SyntaxKind::KW_SELF
        || (kind == SyntaxKind::NAME
            && !matches!(text, "None" | "True" | "False" | "not" | "yield"))
}

/// Whether the number `text` is short enough to have the same value in both languages. A whole
/// number is exact in Laros up to 2^53, which has 16 digits, and 14 after a `0x`.
fn is_exact(text: &str) -> bool {
    text.len() <= 15
}
