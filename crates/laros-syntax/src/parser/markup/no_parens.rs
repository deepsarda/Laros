//! What an `@if`, `@for`, `@match` or `@catch` with no parentheses says to write (Language
//! specification → Markup → Modes → Back to code with @, rule 3). The lexer reads one so where a `{`
//! follows on its line; the parser reads what stands before that, as code.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::{AtKeyword, BareHeader, bare_header, range_usize, ts};
use crate::parser::Parser;
use crate::parser::ahead::{code_at, end_on_line};
use crate::parser::loop_text::{InLaros, Tokens, names_of_catch};

/// Reports the `@if`, `@match` or `@catch` at `keyword`, just consumed, if it has no parentheses.
pub(super) fn report_if_no_parens(p: &mut Parser<'_>, keyword: TextRange) {
    let word = &p.text()[keyword];
    let Some(kw) = AtKeyword::of(word).filter(|_| !p.at(SyntaxKind::L_PAREN)) else {
        return;
    };
    let own = if word == "@catch" {
        catch_in_laros(p, keyword).unwrap_or_else(|| kw.placeholder.to_owned().into())
    } else {
        header_in_parens(p, word, keyword.end().into(), kw.placeholder)
    };
    report_no_parens(p, keyword, own.write_in_parens(word));
}

/// The one error of the `@` keyword at `keyword`, which has no parentheses, with the `advice` to write
/// its header with them. It quotes the line up to the `{`: what of it was read ends at the cursor.
pub(in crate::parser) fn report_no_parens(p: &mut Parser<'_>, keyword: TextRange, advice: Arg) {
    let Some(kw) = AtKeyword::of(&p.text()[keyword]) else {
        return;
    };
    let line = if p.at(SyntaxKind::L_BRACE) && !p.current_break_before() {
        keyword.cover(p.current_range())
    } else {
        let header = header_after(p, keyword.end().into());
        TextRange::new(keyword.start(), keyword.end() + ts(header.quoted_len))
    };
    let args = kw.without_parens(p.quote(line), advice, p.quote(keyword));
    p.error_at(Code::S025, keyword, args);
}

/// The header without parentheses after a keyword that ends at byte `end`.
pub(super) fn header_after(p: &Parser<'_>, end: usize) -> BareHeader {
    bare_header(p.text_in_reach(), end..p.blanks_end(end))
}

/// The condition or the value after a `keyword` with no parentheses, which ends at byte `after`, or
/// `example` where there's none. A `then` that ends it is another language's, and has its own error.
pub(super) fn header_in_parens(
    p: &mut Parser<'_>,
    keyword: &str,
    after: usize,
    example: &str,
) -> InLaros {
    let bare = header_after(p, after);
    let text_end = after + bare.quoted_len;
    let first = code_at(p, after);
    // The text quoted may hold no code, as with a comment alone. What's read first is behind it then.
    if first.start >= text_end || first.kind == SyntaxKind::L_BRACE {
        return example.to_owned().into();
    }
    let start = first.start;
    let mut end = end_on_line(p, start);
    // Without its block, what goes on after it on its line may be a tag, or more text.
    let is_whole = if bare.has_block {
        ends_at_block(p, end)
    } else {
        end = end.min(text_end);
        p.text()[end..text_end].trim().is_empty()
    };
    let pieces = p.pieces_in(start..end);
    let written = Tokens::of(&pieces);
    let before_then = written.before(&["then"]).and_then(Tokens::range);
    let own = before_then.or_else(|| written.range());
    match own.filter(|_| is_whole) {
        Some(own) => p.unread_header_to_show(keyword, range_usize(own.start, own.end)),
        None => InLaros::unknown(),
    }
}

/// Whether nothing stands between byte `at` and the `{` of a block but the end of what's before: a
/// bracket whose other half is missing, or Python's `:`.
fn ends_at_block(p: &Parser<'_>, at: usize) -> bool {
    let next = code_at(p, at);
    let next = match next.kind {
        SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::COLON => code_at(p, next.end),
        _ => next,
    };
    next.kind == SyntaxKind::L_BRACE
}

/// The two names that stand after the `@catch` at `keyword`, if they tell them.
fn catch_in_laros(p: &mut Parser<'_>, keyword: TextRange) -> Option<InLaros> {
    let start = usize::from(keyword.end());
    let end = end_on_line(p, start);
    let pieces = p.pieces_in(start..end);
    names_of_catch(Tokens::of(&pieces)).map(InLaros::from)
}
