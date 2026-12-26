//! Whether braces start with a map's key, read ahead where the grammar's own lookahead can't tell them
//! from a block's (Compiler → 10. The front end → The parser → Where the grammar alone can't choose).

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::tag_starts::TagStarts;

/// Whether a `:` stands behind the first item of the braces at byte `open`, which makes the item a key.
/// However long the item is, it's read to its end.
pub(super) fn start_with_key(p: &mut Parser<'_>, open: usize) -> bool {
    let first = code_at(p, open + 1);
    // Only a statement starts with one of these, or with a tag: markup is no key, since `==` compares
    // none (Language specification → Types → Collections). A key that is an `if` has parentheses.
    let starts_statement = matches!(
        first.kind,
        SyntaxKind::KW_IF
            | SyntaxKind::KW_RETURN
            | SyntaxKind::KW_FOR
            | SyntaxKind::KW_WHILE
            | SyntaxKind::KW_BREAK
            | SyntaxKind::KW_CONTINUE
            | SyntaxKind::KW_MUT
            | SyntaxKind::LT
    );
    if starts_statement {
        return false;
    }
    let mut tags = TagStarts::after(SyntaxKind::L_BRACE);
    let mut token = first;
    loop {
        let before = tags.last();
        match token.kind {
            // `{ x := 1 }` assigns, in Go and Python, as `{ x = 1 }` does.
            SyntaxKind::COLON => {
                return before != SyntaxKind::NAME || !p.text()[token.end..].starts_with('=');
            }
            SyntaxKind::SEMI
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
