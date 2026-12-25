//! The words of other template languages in markup, like `@foreach (…) {` and `@switch (…) {`: each is
//! one error, which says what Laros has (Language specification → Markup → Modes → Back to code with
//! @, rule 3). The lexer tells them, and what each is read as.

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId, messages::S159};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::CodeTokens;
use crate::parser::expr::write_instead;
use crate::parser::loop_text::{InLaros, LoopStart, Tokens, advice_for, opposite_in_laros};
use crate::parser::tag_starts::TagStarts;

/// Reports the word at the cursor, in content, if it's another language's. Returns whether it is one.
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
    let start = LoopStart::markup(word);
    let advice = match written {
        "@foreach" => {
            let own = header.and_then(|header| advice_for(p, start, header.into()));
            own.unwrap_or_else(|| write_instead(&start.example()))
        }
        // Markup repeats what it shows for the items of a list alone.
        "@while" => write_instead(&start.example()),
        "@switch" => match_instead(p, "@match", header),
        "@unless" => opposite(p, header).write_instead("@if"),
        _ => else_if_instead(p, header),
    };
    let message = S159 {
        word: p.quote(word),
        fix: advice,
    };
    p.error_at(message, word);
    true
}

/// The advice to write an `else if` with the condition at `header`, in place of a word that Laros has
/// not.
pub(in crate::parser) fn else_if_instead(p: &mut Parser<'_>, header: Option<TextRange>) -> Arg {
    shown(p, "if", header).write_instead("else if")
}

/// The advice to write an `else if` with the condition at `header`, for an `else` that lacks its `if`.
pub(in crate::parser) fn else_with_if(p: &mut Parser<'_>, header: TextRange) -> Arg {
    let laros = shown(p, "if", Some(header));
    let line = format!("else if ({}) {{ … }}", laros.code);
    laros.with_texts(&line, NoteId::WriteIt, NoteId::WriteItOrInAText)
}

/// The advice to write a `match` of the value at `header`, in place of another language's `switch`.
/// `keyword` has its `@` where one is needed.
pub(in crate::parser) fn match_instead(
    p: &mut Parser<'_>,
    keyword: &str,
    header: Option<TextRange>,
) -> Arg {
    shown(p, keyword, header).write_instead(keyword)
}

/// What stands at `header`, for the advice of another language's word to write a `keyword` with it.
/// What's wrong there [is left to that advice](Parser::leave_header_to_word) where it shows it all.
pub(in crate::parser) fn shown(
    p: &mut Parser<'_>,
    keyword: &str,
    header: Option<TextRange>,
) -> InLaros {
    let Some(header) = header else {
        return InLaros::unknown();
    };
    let laros = p.unread_header_to_show(keyword, header);
    p.leave_header_to_word(header, &laros);
    laros
}

/// The condition that's true where the one at `header` isn't, [shown](shown) in the same way.
pub(in crate::parser) fn opposite(p: &mut Parser<'_>, header: Option<TextRange>) -> InLaros {
    let unknown = || InLaros::from(format!("!({})", InLaros::unknown().code));
    let Some(header) = header.filter(|header| !header.is_empty()) else {
        return unknown();
    };
    let pieces = p.pieces_in(header.into());
    let laros = opposite_in_laros(Tokens::of(&pieces), |code| p.takes_not(code));
    let Some(laros) = laros.filter(|laros| p.kind_of_inserted(&laros.code).is_some()) else {
        return unknown();
    };
    p.leave_header_to_word(header, &laros);
    laros
}

/// What the parentheses after byte `at` hold, when a `{` follows them, which may stand on the lines
/// below.
pub(in crate::parser) fn parens_before_block(p: &mut Parser<'_>, at: usize) -> Option<TextRange> {
    let (inside, next) = parens_after(p, at)?;
    (next == SyntaxKind::L_BRACE).then_some(inside)
}

/// What the parentheses after byte `at` hold, and the kind of the token after them. They're read as
/// code: the condition may hold a `)` in a string or in an element, and stand on the lines below.
pub(in crate::parser) fn parens_after(
    p: &mut Parser<'_>,
    at: usize,
) -> Option<(TextRange, SyntaxKind)> {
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
    let next = code.next(p).kind;
    let inside = &text[open.end..close.start];
    let start = open.end + (inside.len() - inside.trim_start().len());
    Some((range_usize(start, start + inside.trim().len()), next))
}
