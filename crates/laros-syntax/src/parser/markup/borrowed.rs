//! The words of other template languages in markup, like `@foreach (…) {` and `@switch (…) {`: each is
//! one error, which says what Laros has (Language specification → Markup → Modes → Back to code with
//! @, rule 3). The lexer tells them, and what each is read as.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::CodeTokens;
use crate::parser::expr::write_instead;
use crate::parser::loop_text::{InLaros, LoopStart, Tokens, advice_for, opposite_in_laros};

/// Reports the word at the cursor, in content, if it's another language's. Returns whether the advice
/// writes the header that follows it, with Laros's operators.
pub(super) fn report_borrowed_word(p: &mut Parser<'_>) -> bool {
    let word = p.current_range();
    let written = &p.text()[word];
    let is_borrowed = matches!(
        written,
        "@foreach" | "@while" | "@switch" | "@unless" | "@elseif" | "@elsif" | "@elif"
    );
    if !is_borrowed {
        return false;
    }
    let header = parens_before_block(p, word.end().into());
    let advice = match written {
        "@foreach" => {
            let own = header.and_then(|header| advice_for(p, LoopStart::MARKUP, header.into()));
            own.unwrap_or_else(|| write_instead(&LoopStart::MARKUP.example()))
        }
        // Markup repeats what it shows for the items of a list alone.
        "@while" => write_instead(&LoopStart::MARKUP.example()),
        "@switch" => shown(p, "@match", header, "x").write_instead("@match"),
        "@unless" => opposite(p, header).write_instead("@if"),
        _ => else_if_instead(p, header),
    };
    let args = [p.quote(word), advice];
    p.error_at(Code::S159, word, args);
    written != "@while"
}

/// The advice to write an `else if` with the condition at `header`.
pub(super) fn else_if_instead(p: &Parser<'_>, header: Option<TextRange>) -> Arg {
    shown(p, "if", header, "b").write_instead("else if")
}

/// What stands at `header`, for the advice to write a `keyword` with it, or `example` where that's
/// nothing.
fn shown(p: &Parser<'_>, keyword: &str, header: Option<TextRange>, example: &str) -> InLaros {
    header.map_or_else(InLaros::unknown, |header| {
        p.header_or(keyword, header, example)
    })
}

/// The condition that's true where the one at `header` isn't.
fn opposite(p: &Parser<'_>, header: Option<TextRange>) -> InLaros {
    let Some(header) = header else {
        return InLaros::unknown();
    };
    if header.is_empty() {
        return "!a".to_owned().into();
    }
    let pieces = p.pieces_in(header.into());
    let laros = opposite_in_laros(Tokens::of(&pieces));
    laros
        .filter(|laros| p.kind_of_inserted(&laros.code).is_some())
        .unwrap_or_else(InLaros::unknown)
}

/// What the parentheses after byte `at` hold, when a `{` follows them. They're read as code: the
/// condition may hold a `)` in a string, and it and the `{` may stand on the lines below.
pub(super) fn parens_before_block(p: &Parser<'_>, at: usize) -> Option<TextRange> {
    /// How far the `{` is looked for, in bytes. What stands here may be text, where a `(` or a `/*`
    /// is never closed, so without an end each such word would read the rest of the file again.
    const LONGEST_HEADER: usize = 1_000;
    let text = p.text();
    let end = text.floor_char_boundary(at + LONGEST_HEADER);
    let mut code = CodeTokens::within(at, end);
    let open = code.next(p);
    if open.kind != SyntaxKind::L_PAREN {
        return None;
    }
    let mut depth = 1_usize;
    let close = loop {
        let token = code.next(p);
        match token.kind {
            SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::AT_BRACE
            | SyntaxKind::DOLLAR_L_BRACE => depth += 1,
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
