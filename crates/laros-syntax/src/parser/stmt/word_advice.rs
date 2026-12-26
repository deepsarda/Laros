//! What stands in the parentheses of a header that isn't read yet, and the advice for an `else` that lacks its
//! `if`, which writes that (Language specification → Statements → Statements of other languages).

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::CodeTokens;
use crate::parser::tag_starts::TagStarts;

/// The advice to write an `else if` with the condition at `header`, for an `else` that lacks its `if`.
pub(super) fn else_with_if(p: &mut Parser<'_>, header: TextRange) -> Arg {
    let laros = p.unread_header_to_show("if", header);
    p.leave_header_to_word(header, &laros);
    let line = format!("else if ({}) {{ … }}", laros.code);
    laros.with_texts(&line, NoteId::WriteIt, NoteId::WriteItOrInAText)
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
