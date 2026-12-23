//! Types that TypeScript joins with a `&`, `User & Address`: a type with the fields of both, which
//! Laros doesn't make out of others.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::Ahead;

/// The kind of a token that is all of some joined types: a node's, which no other token has.
pub(super) const JOINED_TYPES: SyntaxKind = SyntaxKind::PAREN_TYPE;

/// A part of a type between two of its brackets, `|`s, `,`s and the like.
#[derive(Debug, Default)]
struct Part {
    /// Its first token.
    first: usize,
    is_joined: bool,
    /// Whether a type in it has no fields: `string & Brand` says of a text what a newtype would.
    has_plain: bool,
}

/// Makes one token of each run of types that a `&` joins in `tokens`, a type's, and returns where
/// the first of them stands whose fields could be a record's. One around another counts as first.
pub(super) fn join(tokens: &mut Vec<Ahead>) -> Option<TextRange> {
    if !tokens.iter().any(is_and) {
        return None;
    }
    let mut made = None;
    let mut joined: Vec<Ahead> = Vec::with_capacity(tokens.len());
    let mut around: Vec<Part> = Vec::new();
    let mut part = Part::default();
    for &token in &*tokens {
        let opens = matches!(
            token.kind,
            SyntaxKind::LT | SyntaxKind::L_PAREN | SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET
        );
        let closes = matches!(
            token.kind,
            SyntaxKind::GT | SyntaxKind::R_PAREN | SyntaxKind::R_BRACE | SyntaxKind::R_BRACKET
        );
        let parts = matches!(
            token.kind,
            SyntaxKind::PIPE
                | SyntaxKind::COMMA
                | SyntaxKind::SEMI
                | SyntaxKind::COLON
                | SyntaxKind::FAT_ARROW
        );
        // A field may end with its line.
        let on_next_line = token.break_before
            && token.kind == SyntaxKind::NAME
            && joined.last().is_some_and(|last| !is_and(last));
        if closes || parts || on_next_line {
            end_part(&mut joined, &part, &mut made);
        }
        if closes && let Some(outer) = around.pop() {
            part = outer;
        }
        if on_next_line {
            part = Part {
                first: joined.len(),
                ..Part::default()
            };
        }
        match token.kind {
            SyntaxKind::REFUSED_BIT_AND => part.is_joined = true,
            SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN => {
                part.has_plain = true;
            }
            _ => {}
        }
        joined.push(token);
        if opens || parts {
            let next = Part {
                first: joined.len(),
                ..Part::default()
            };
            let before = std::mem::replace(&mut part, next);
            if opens {
                around.push(before);
            }
        }
    }
    end_part(&mut joined, &part, &mut made);
    *tokens = joined;
    made
}

const fn is_and(token: &Ahead) -> bool {
    matches!(token.kind, SyntaxKind::REFUSED_BIT_AND)
}

/// Makes one token of `part`, the end of `tokens`, if a `&` joins it.
fn end_part(tokens: &mut Vec<Ahead>, part: &Part, made: &mut Option<TextRange>) {
    if !part.is_joined {
        return;
    }
    let (Some(&first), Some(&last)) = (tokens.get(part.first), tokens.last()) else {
        return;
    };
    let whole = range_usize(first.start, last.end);
    if !part.has_plain && made.is_none_or(|inside| whole.contains_range(inside)) {
        *made = Some(whole);
    }
    tokens.truncate(part.first);
    tokens.push(Ahead {
        kind: JOINED_TYPES,
        end: last.end,
        ..first
    });
}
