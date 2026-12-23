//! `@if` in markup content, the `else` that continues it, and the `else` or `@else` that
//! continues nothing (Language specification → Markup → Modes → Back to code with @, rules 2 and 6;
//! Compiler → The front end → The parser → Where the grammar alone can't choose).

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::lexer::{
    ElseIf, Mode, bare_header, else_if_word, ends_at_keyword, one_word_else_if, starts_tag,
    test_or, ts,
};
use crate::parser::ahead::CodeTokens;
use crate::parser::cursor::SwallowedElse;
use crate::parser::stmt::{self, Branch, eat_then, parse_condition};
use crate::parser::{Parser, note, token};

use super::control::{parse_markup_body, skip_comment_for_block};

/// How an `if` of the chain is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IfHead {
    /// `@if`, one token of content, whose lexer reports the parentheses it lacks.
    Markup,
    /// The `if (` of an `else if`: code.
    Code,
    /// The `if` of an `else if` without its parentheses, which [`eat_else`] has reported.
    Bare,
    /// The `elseif` or `@elseif` of another language, which [`eat_else`] has taken whole and
    /// reported.
    OneWord,
    /// In the text of a string left open in the block before it, with its header.
    Swallowed,
}

/// The word that goes on with an `@if` after its block, with a refused `@` before it or without.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser) enum ElseWord<'a> {
    /// `else`, whatever follows it.
    Else,
    /// Another language's `elseif`, with its parentheses and its block after it.
    ElseIf(ElseIf<'a>),
}

/// What follows an `else` that continues an `@if`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AfterElse {
    /// Its block, at the `{`.
    Block,
    /// An `if`, at the `if` or at a refused `@` before it.
    If(IfHead),
    /// Neither, which [`eat_else`] has reported: content.
    Content,
}

/// An `@if` with every `else` after it, from the `@if`, in `Mode::Content`, handing that mode
/// back. An `else` straight after the last `else`'s block continues nothing, and is an error
/// beside the `@if` ([`parse_extra_else`]).
pub(super) fn parse_markup_if(p: &mut Parser<'_>) {
    let mut ended_in_else = parse_if_chain(p, IfHead::Markup);
    while ended_in_else && let Some(word) = else_after_block(p) {
        ended_in_else = parse_extra_else(p, word);
    }
    p.switch_mode(Mode::Content);
}

/// `@if (c) { … } else if (d) { … } else { … }` from the `if` written as `head` says,
/// iteratively: the shape of `IF_STMT`, so each branch's condition and block stay together. An
/// `else` is an `ELSE_BRANCH` holding the next `MARKUP_IF` (starting at its `if`) or the last
/// block. Leaves `Mode::Code`. Returns whether the chain ended with a last `else`'s block.
fn parse_if_chain(p: &mut Parser<'_>, mut head: IfHead) -> bool {
    let mut open_markers = Vec::new();
    let ended_in_else = loop {
        let if_m = p.start();
        // A keyword with an `@` has had the parentheses its header lacks reported
        // ([`Parser::keyword_paren_header`]).
        let keyword = match head {
            IfHead::Markup => Some("@if"),
            IfHead::Code => {
                stmt::eat_stray_at(p);
                Some("if")
            }
            IfHead::Bare => {
                p.eat(SyntaxKind::AT);
                Some("@if")
            }
            IfHead::OneWord => Some("if"),
            IfHead::Swallowed => None,
        };
        if let Some(keyword) = keyword {
            // The error of these words of other languages writes the whole header.
            let is_written = head == IfHead::OneWord
                || (head == IfHead::Markup
                    && matches!(p.current_text(), "@unless" | "@elseif" | "@elif"));
            if head != IfHead::OneWord {
                p.bump(); // `@if`, or the `if` after an `else`
            }
            p.switch_mode(Mode::Code);
            let from = p.checkpoint();
            let header = parse_condition(p, keyword);
            if is_written {
                p.leave_operators_to_advice(from, keyword);
            }
            if let Some(then) = eat_then(p, Branch::Markup) {
                then.report(p, Branch::Markup);
            }
            parse_markup_body(p, header, stmt::parse_ui_body);
        } else {
            stmt::parse_ui_body(p);
        }
        open_markers.push((if_m, SyntaxKind::MARKUP_IF));

        if let Some(next) = p.at_swallowed_else() {
            open_markers.push((p.start(), SyntaxKind::ELSE_BRANCH));
            if next == SwallowedElse::Block {
                stmt::parse_ui_body(p);
                break true;
            }
            head = IfHead::Swallowed;
            continue;
        }
        let Some(word) = else_after_block(p) else {
            break false;
        };
        let else_m = p.start();
        let next = eat_else(p, word);
        open_markers.push((else_m, SyntaxKind::ELSE_BRANCH));
        match next {
            AfterElse::If(next_head) => head = next_head,
            AfterElse::Block => {
                stmt::parse_ui_body(p);
                break true;
            }
            AfterElse::Content => {
                skip_comment_for_block(p);
                break false;
            }
        }
    };

    for (m, kind) in open_markers.into_iter().rev() {
        m.complete(p, kind);
    }
    ended_in_else
}

/// The `word` that [`else_after_block`] found after the block of the chain's last `else`: one error
/// at it (`S130`), whatever else is wrong with it, in an error node with its block or its `if`
/// chain, which are still code, so what's inside is checked. Returns whether that ended with a last
/// `else`'s block in turn.
fn parse_extra_else(p: &mut Parser<'_>, word: ElseWord<'_>) -> bool {
    let err_m = p.start();
    let mut written = p.current_range();
    if p.raw_token(0).0 == SyntaxKind::AT {
        written = written.cover(p.nth_range(1));
    }
    p.error_at(Code::S130, written, []);
    let (after, swallowed) = p.quietly(|p| eat_else(p, word));
    p.report_unless_said(swallowed, true);
    let ended_in_else = match after {
        AfterElse::Block => {
            stmt::parse_ui_body(p);
            true
        }
        AfterElse::If(head) => parse_if_chain(p, head),
        AfterElse::Content => {
            skip_comment_for_block(p);
            false
        }
    };
    err_m.complete(p, SyntaxKind::ERROR);
    ended_in_else
}

/// The `else` that continues an `@if`, if one stands at the cursor, which is in code right after the
/// `@if`'s block: the word `else`, whatever follows it, with only spaces, line breaks and comments
/// before it. An `@else` is refused and read as `else`, where it's the whole word a markup keyword
/// is (`me@else.com` right after the `}` is text).
///
/// Anything else there is content, which its own lexer reads again from the `}`. The code lexer
/// reads only a word that starts like an `else`: text like a `/*` would send it to the file's
/// end, and say what's wrong with code that isn't there.
///
/// The `else` is the `@if`'s however far left it stands, so the second parse finds it on a line
/// that ends an element left open around them too ([`Parser::raw_token`]).
///
/// An `elseif (b) {` or `@elseif (b) {`, one word, goes on with it too. Without its parentheses or
/// its block it's text, as any other word is.
pub(in crate::parser) fn else_after_block<'a>(p: &mut Parser<'a>) -> Option<ElseWord<'a>> {
    let start = p.blanks_end();
    let after = &p.text_in_reach()[start..];
    let word = after.strip_prefix('@').unwrap_or(after);
    let has_at = word.len() < after.len();
    let one_word = match one_word_else_if(word) {
        None if !has_at => else_if_in_code(p, start),
        found => found,
    };
    if let Some(else_if) = one_word {
        let is_read = p.raw_token(usize::from(has_at)).0 == SyntaxKind::NAME;
        return is_read.then_some(ElseWord::ElseIf(else_if));
    }
    let after_word = word.strip_prefix("else")?;
    let is_else = match p.raw_token(0).0 {
        SyntaxKind::KW_ELSE => true,
        SyntaxKind::AT => p.raw_token(1).0 == SyntaxKind::KW_ELSE && ends_at_keyword(after_word),
        _ => false,
    };
    is_else.then_some(ElseWord::Else)
}

/// The `elseif (b) {` at byte `at`, as code reads one. The condition may hold a `)` in a string, and
/// it and the `{` may stand on the lines below, as those of an `else if` may.
fn else_if_in_code<'a>(p: &Parser<'a>, at: usize) -> Option<ElseIf<'a>> {
    /// How far the `{` is looked for, in bytes. What stands here may be text, where a `(` or a `/*`
    /// is never closed, so without an end each such word would read the rest of the file again.
    const LONGEST_HEADER: usize = 1_000;
    let text = p.text();
    let word = else_if_word(&text[at..])?;
    let start = at + word.len();
    let end = text.floor_char_boundary(start + LONGEST_HEADER);
    let mut code = CodeTokens::within(start, end);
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
    let own = text[open.end..close.start].trim();
    (code.next(p).kind == SyntaxKind::L_BRACE).then_some(ElseIf {
        word,
        own: if own.contains('\n') { "…" } else { own },
    })
}

/// Eats the `word` that [`else_after_block`] found, and reports the one thing wrong with it: that
/// it's another language's (`S159`), the braces or parentheses it lacks (`S025`, whose fix writes no
/// `@` either), or else its `@` (`S034`).
fn eat_else(p: &mut Parser<'_>, word: ElseWord<'_>) -> AfterElse {
    let stray_at = (p.raw_token(0).0 == SyntaxKind::AT).then(|| p.current_range());
    if let ElseWord::ElseIf(else_if) = word {
        let name = p.nth_range(usize::from(stray_at.is_some()));
        let written = stray_at.map_or(name, |at| at.cover(name));
        let args = [p.quote(written), else_if.instead()];
        p.error_at(Code::S159, written, args);
        let err = p.start();
        if stray_at.is_some() {
            p.bump(); // `@`
        }
        p.bump(); // `elseif`
        err.complete(p, SyntaxKind::ERROR);
        return AfterElse::If(IfHead::OneWord);
    }
    if stray_at.is_some() {
        p.bump(); // `@`
    }
    let keyword = p.current_range();
    let written = stray_at.map_or(keyword, |at| at.cover(keyword));
    p.bump(); // `else`

    if p.at(SyntaxKind::L_BRACE) {
        if let Some(at) = stray_at {
            stmt::report_stray_at(p, at, keyword);
        }
        return AfterElse::Block;
    }
    let if_at = usize::from(stmt::stray_at_keyword(p).is_some());
    if p.nth(if_at) != SyntaxKind::KW_IF {
        report_missing_braces(p, written);
        return AfterElse::Content;
    }
    if p.nth(if_at + 1) != SyntaxKind::L_PAREN {
        report_missing_parens(p, written, if_at);
        return AfterElse::If(IfHead::Bare);
    }
    if let Some(at) = stray_at {
        stmt::report_stray_at(p, at, keyword);
    }
    AfterElse::If(IfHead::Code)
}

/// `S025` for the `else` or `@else` at `written`, just consumed, with neither a block nor an
/// `if` after it.
fn report_missing_braces(p: &mut Parser<'_>, written: TextRange) {
    let quoted_end = written.end() + ts(quoted_after_else(&p.text()[written.end().into()..]));
    let fix = token("else { … }");
    report_no_construct(p, written, quoted_end, "", NoteId::ItsBraces, fix);
}

/// `S025` for the `else` or `@else` at `written`, just consumed, whose `if`, lookahead token
/// `if_at`, has no parentheses after it.
fn report_missing_parens(p: &mut Parser<'_>, written: TextRange, if_at: usize) {
    let after = text_after(p, if_at);
    let header = bare_header(after);
    let quoted = after[..header.quoted_len].trim_end();
    let quoted_end = p.nth_range(if_at).end() + ts(quoted.len());
    let test = test_or("if", header.own, "x");
    let fix = test.quoted(&format!("else if ({}) {{", test.code));
    let needs = NoteId::ParensAroundCondition;
    report_no_construct(p, written, quoted_end, " if", needs, fix);
}

/// `S025` at the `else` or `@else` at `written`: it's quoted up to `quoted_end`, called an
/// `else` with `and_if` after the word, and lacks what `needs` says. `fix` is the code to write, quoted.
fn report_no_construct(
    p: &mut Parser<'_>,
    written: TextRange,
    quoted_end: TextSize,
    and_if: &str,
    needs: NoteId,
    fix: Arg,
) {
    let word = &p.text()[written];
    // What shows the word as text: `@@` writes an `@`, and an insertion shows a string.
    let escape = if word.starts_with('@') {
        "@@else"
    } else {
        "@{\"else\"}"
    };
    let args = [
        p.quote(TextRange::new(written.start(), quoted_end)),
        Arg::Text(format!("an {word}{and_if}").into()),
        note(needs),
        fix,
        p.quote(written),
        Arg::Text(escape.into()),
    ];
    p.error_at(Code::S025, written, args);
}

/// How much of `after`, the text after an `else` with no block, the message quotes: a start tag
/// that follows it on its line, up to the tag's `>`, or the next tag when it has none; otherwise
/// the text up to a tag, a brace or the line's end.
fn quoted_after_else(after: &str) -> usize {
    let next = after.trim_start_matches([' ', '\t']);
    let is_start_tag = next.starts_with('<') && !next.starts_with("</") && starts_tag(next, 0);
    let quoted = if is_start_tag {
        // The `>` of a `=>` in an attribute's handler closes no tag.
        let end = next
            .match_indices(['<', '>', '\n'])
            .find(|&(at, end)| at > 0 && (end != ">" || !next[..at].ends_with('=')));
        end.map_or(next, |(at, end)| &next[..at + usize::from(end == ">")])
            .trim_end()
    } else {
        let end = next.find(['<', '{', '\n']).unwrap_or(next.len());
        // An `@` right before the `{` is the insertion's.
        next[..end].trim_end_matches(|c: char| c == '@' || c.is_whitespace())
    };
    if quoted.is_empty() {
        0
    } else {
        after.len() - next.len() + quoted.len()
    }
}

/// The text after lookahead token `n`.
fn text_after<'a>(p: &mut Parser<'a>, n: usize) -> &'a str {
    let end = usize::from(p.nth_range(n).end());
    &p.text()[end..]
}

/// An `@else` that follows no `@if` block (`S026`): one error node with its block. Starts at its
/// `@`, in `Mode::Content`, and leaves `Mode::Code`.
pub(super) fn parse_stray_at_else(p: &mut Parser<'_>) {
    let err_m = p.start();
    p.switch_mode(Mode::Code);
    let written = p.current_range().cover(p.nth_range(1));
    p.error_at(Code::S026, written, []);
    p.bump(); // `@`
    p.bump(); // `else`
    if p.at(SyntaxKind::L_BRACE) {
        stmt::parse_block(p);
    }
    err_m.complete(p, SyntaxKind::ERROR);
}
