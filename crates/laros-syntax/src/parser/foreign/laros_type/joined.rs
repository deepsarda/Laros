//! Types that TypeScript joins with a `&`, `User & Address`: a type with the fields of both, which
//! Laros doesn't make out of others.

use crate::SyntaxKind;
use crate::parser::ahead::Ahead;

/// The kind of a token that is all of some joined types: a node's, which no other token has.
pub(super) const JOINED_TYPES: SyntaxKind = SyntaxKind::PAREN_TYPE;

/// A part of a type between two of its brackets, `|`s, `,`s and the like.
#[derive(Debug, Default)]
struct Part {
    /// Its first token.
    first: usize,
    is_joined: bool,
}

/// Makes one token of each run of types that a `&` joins in `tokens`, a type's.
pub(super) fn join(tokens: &mut Vec<Ahead>) {
    if !tokens.iter().any(is_and) {
        return;
    }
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
            end_part(&mut joined, &part);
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
        part.is_joined |= is_and(&token);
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
    end_part(&mut joined, &part);
    *tokens = joined;
}

const fn is_and(token: &Ahead) -> bool {
    matches!(token.kind, SyntaxKind::REFUSED_BIT_AND)
}

/// Makes one token of `part`, the end of `tokens`, if a `&` joins it.
fn end_part(tokens: &mut Vec<Ahead>, part: &Part) {
    if !part.is_joined {
        return;
    }
    let (Some(&first), Some(&last)) = (tokens.get(part.first), tokens.last()) else {
        return;
    };
    tokens.truncate(part.first);
    tokens.push(Ahead {
        kind: JOINED_TYPES,
        end: last.end,
        ..first
    });
}
