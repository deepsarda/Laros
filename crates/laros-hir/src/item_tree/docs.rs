//! Documentation comment extraction for declarations (Compiler → 10. The front end → Name resolution → A file's items, exports and kind: `docs(item)`).

use laros_syntax::{SyntaxKind, SyntaxNode, SyntaxNodePtr, SyntaxToken};

use crate::literal::with_line_feeds;

/// The documentation of the declaration at `ptr`: the text of the one comment directly above it,
/// on lines of its own (Language specification → Lexical structure → Comments, rule 6). The
/// comment ends on the line before the declaration's first, and nothing else stands on the lines
/// it takes, so a comment that ends a line of code, or stands on the declaration's own line,
/// documents nothing.
#[must_use]
pub fn docs_for_item(root: &SyntaxNode, ptr: &SyntaxNodePtr) -> Option<String> {
    // A node starts with no trivia, so what stands before a declaration is read token by token,
    // whichever nodes hold it: the comment above an `impl`'s first function is the `impl`'s.
    let first = ptr.to_node(root).first_token()?;
    let line_break = before_spaces(&first)?;
    if line_break.kind() != SyntaxKind::NEWLINE {
        return None;
    }
    let comment = before_spaces(&line_break)?;
    let text = comment_text(&comment)?;
    starts_its_line(&comment).then(|| with_line_feeds(text).into_owned())
}

/// The token before `token`, spaces and tabs left out.
fn before_spaces(token: &SyntaxToken) -> Option<SyntaxToken> {
    std::iter::successors(token.prev_token(), SyntaxToken::prev_token)
        .find(|before| before.kind() != SyntaxKind::WHITESPACE)
}

/// Whether only spaces and tabs stand before `token` on its line. A byte-order mark is no text
/// anyone wrote.
fn starts_its_line(token: &SyntaxToken) -> bool {
    before_spaces(token)
        .is_none_or(|before| matches!(before.kind(), SyntaxKind::NEWLINE | SyntaxKind::BOM))
}

/// What a comment says, between its marks. A `//` or `/* */`, refused with an error that writes
/// it as `<!-- -->`, is read as that comment. `None` for a token that is no comment, a stray
/// `-->` included.
fn comment_text(token: &SyntaxToken) -> Option<&str> {
    if token.kind() != SyntaxKind::COMMENT {
        return None;
    }
    let text = token.text();
    let inner = if let Some(rest) = text.strip_prefix("<!--") {
        rest.strip_suffix("-->").unwrap_or(rest)
    } else if let Some(rest) = text.strip_prefix("/*") {
        rest.strip_suffix("*/").unwrap_or(rest)
    } else {
        text.strip_prefix("//")?
    };
    Some(inner.trim())
}
