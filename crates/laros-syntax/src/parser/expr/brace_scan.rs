//! Whether braces start with a map's key, read ahead where the grammar's own lookahead can't tell them
//! from a block's (Compiler → 10. The front end → The parser → Where the grammar alone can't choose).

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::tag_starts::TagStarts;

/// Whether the braces at byte `open` start with a word that only a statement starts with. With a `:` or a
/// `,` behind it, the word was meant as a name.
pub(super) fn start_with_word(p: &mut Parser<'_>, open: usize) -> bool {
    let first = code_at(p, open + 1);
    matches!(
        first.kind,
        SyntaxKind::KW_IF
            | SyntaxKind::KW_RETURN
            | SyntaxKind::KW_FOR
            | SyntaxKind::KW_WHILE
            | SyntaxKind::KW_BREAK
            | SyntaxKind::KW_CONTINUE
            | SyntaxKind::KW_MUT
    ) && !matches!(
        code_at(p, first.end).kind,
        SyntaxKind::COLON | SyntaxKind::COMMA
    )
}

/// Whether the braces at byte `open` hold something that starts with no map's key.
pub(in crate::parser) fn start_with_statement(p: &mut Parser<'_>, open: usize) -> bool {
    let first = code_at(p, open + 1).kind;
    !matches!(first, SyntaxKind::R_BRACE | SyntaxKind::PLACEHOLDER) && !start_with_key(p, open)
}

/// Whether the braces at byte `open`, which may be a block's, start with a map's key. There a key that is an
/// `if` has parentheses, and markup is none, since `==` compares none (Language specification → Types →
/// Collections).
pub(super) fn start_with_key(p: &mut Parser<'_>, open: usize) -> bool {
    let first = code_at(p, open + 1).kind;
    first != SyntaxKind::LT && !start_with_word(p, open) && colon_ends_first_item(p, open)
}

/// Whether the braces at byte `open`, which are no block's, start with a key that's an `if` or markup.
pub(super) fn start_with_if_or_markup_as_key(p: &mut Parser<'_>, open: usize) -> bool {
    let first = code_at(p, open + 1).kind;
    matches!(first, SyntaxKind::KW_IF | SyntaxKind::LT) && colon_ends_first_item(p, open)
}

/// Whether a `:` stands behind the first item of the braces at byte `open`. However long the item is, it's
/// read to its end.
fn colon_ends_first_item(p: &mut Parser<'_>, open: usize) -> bool {
    let mut tags = TagStarts::after(SyntaxKind::L_BRACE);
    let mut token = code_at(p, open + 1);
    loop {
        let before = tags.last();
        match token.kind {
            // `{ x := 1 }` assigns, in Go and Python, as `{ x = 1 }` does.
            SyntaxKind::COLON => {
                return before != SyntaxKind::NAME || !p.text()[token.end..].starts_with('=');
            }
            SyntaxKind::EQ
            | SyntaxKind::SEMI
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::EOF => return false,
            _ if token.starts_another(before) => return false,
            _ => {}
        }
        let end = p.pass_unit(token, &mut tags);
        token = code_at(p, end);
    }
}
