//! `@if` in markup content, the `else` that continues it, and the `else` or `@else` that
//! continues nothing (Language specification → Markup → Modes → Back to code with @, rules 2 and 6;
//! Compiler → The front end → The parser → Where the grammar alone can't choose).

use laros_base::TextRange;
use laros_diagnostics::{messages::S075, words::Place};

use crate::SyntaxKind;
use crate::lexer::{Mode, else_if_word, ends_at_keyword, one_word_else_if};
use crate::parser::cursor::{MarkupBlock, SwallowedElse};
use crate::parser::stmt::{self, Branch, eat_then, parens_before_block, parse_condition};
use crate::parser::{HeaderEnd, Parser};

use super::control::{parse_markup_body, report_borrowed_word, skip_comment_for_block};
use super::incomplete::read_header;
use super::svelte_tags;

/// How an `if` of the chain is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IfHead {
    /// `@if`, one token of content, or a word of another language that's read as one.
    Markup,
    /// The `if` of an `else if`: code.
    Code,
    /// The `elseif` or `@elseif` of another language, or an `else` that lacks its `if`, which
    /// [`eat_else`] has taken whole and reported: the header is next.
    OneWord,
    /// In the text of a string left open in the block before it, with its header.
    Swallowed,
}

/// The word that goes on with an `@if` after its block, with a refused `@` before it or without.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) enum ElseWord {
    /// `else`, whatever follows it.
    Else,
    /// Another language's `elseif`, with its parentheses and its block after it.
    ElseIf,
}

/// What follows an `else` that continues an `@if`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AfterElse {
    /// Its block, at the `{`.
    Block,
    /// An `if`, at the `if` or at a refused `@` before it.
    If(IfHead),
    /// Neither: its block lacks its braces, or content stands there.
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
        match head {
            IfHead::Swallowed => parse_block(p),
            IfHead::Markup | IfHead::Code | IfHead::OneWord => {
                let (keyword, header) = parse_if_header(p, head);
                if let Some(then) = eat_then(p, Branch::Markup) {
                    then.report(p, Branch::Markup);
                }
                parse_markup_body(p, keyword, header, parse_block);
            }
        }
        open_markers.push((if_m, SyntaxKind::MARKUP_IF));

        if let Some(next) = p.at_swallowed_else() {
            open_markers.push((p.start(), SyntaxKind::ELSE_BRANCH));
            if next == SwallowedElse::Block {
                parse_block(p);
                break true;
            }
            head = IfHead::Swallowed;
            continue;
        }
        let Some(word) = else_after_block(p) else {
            break false;
        };
        let else_m = p.start();
        let next = eat_else(p, word, false);
        open_markers.push((else_m, SyntaxKind::ELSE_BRANCH));
        match next {
            AfterElse::If(next_head) => head = next_head,
            AfterElse::Block => {
                parse_block(p);
                break true;
            }
            AfterElse::Content => {
                let word = p.last_token_range().unwrap_or_default();
                parse_markup_body(p, word, HeaderEnd::Closed, parse_block);
                break false;
            }
        }
    };

    for (m, kind) in open_markers.into_iter().rev() {
        m.complete(p, kind);
    }
    ended_in_else
}

fn parse_block(p: &mut Parser<'_>) {
    svelte_tags::parse_block(p, MarkupBlock::If);
}

/// The keyword and the header of the `if` written as `head` says, up to its block.
fn parse_if_header(p: &mut Parser<'_>, head: IfHead) -> (TextRange, HeaderEnd) {
    let is_markup = head == IfHead::Markup;
    if is_markup {
        report_borrowed_word(p);
    } else if head == IfHead::Code {
        stmt::eat_stray_at(p);
    }
    if head != IfHead::OneWord {
        p.bump(); // `@if`, or the `if` after an `else`
    }
    p.switch_mode(Mode::Code);
    // The word taken last is it, or stands for it.
    let keyword = p.last_token_range().unwrap_or_default();
    let header = if is_markup {
        read_header(p, keyword, |p| parse_condition(p, "@if"))
    } else {
        parse_condition(p, "if")
    };
    (keyword, header)
}

/// The `word` that [`else_after_block`] found after the block of the chain's last `else`: one error
/// at it, whatever else is wrong with it, in an error node with its block or its `if` chain, which are
/// still code, so what's inside is checked. Returns whether that ended with a last `else`'s block in turn.
///
/// An `else` may be a word of the text, with braces of the text behind it. The quick fix writes those as
/// text too, so that they aren't the next error.
fn parse_extra_else(p: &mut Parser<'_>, word: ElseWord) -> bool {
    let err_m = p.start();
    let mut written = p.current_range();
    if p.raw_token(0).0 == SyntaxKind::AT {
        written = written.cover(p.nth_range(1));
    }
    let next = eat_else(p, word, true);
    let (open, before) = (p.current_range(), p.checkpoint());
    let ended_in_else = match next {
        AfterElse::Block => {
            parse_block(p);
            true
        }
        AfterElse::If(head) => parse_if_chain(p, head),
        AfterElse::Content => {
            skip_comment_for_block(p);
            false
        }
    };
    let message = S075::SecondInPageText {};
    let is_right = next == AfterElse::Block && p.clean_since(before);
    if let Some(close) = p.last_token_range().filter(|_| is_right) {
        let changes = [(written, "@{\"else\"}"), (open, r"\{"), (close, r"\}")];
        let changes = changes.map(|(at, text)| (at, text.to_owned()));
        p.error_with_unsafe_changes(message, written, changes);
    } else {
        p.error_at(message, written);
    }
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
/// An `elseif (b) {` or `@elseif (b) {`, one word, goes on with it too. Without its block it's text, as any
/// other word is.
pub(in crate::parser) fn else_after_block(p: &mut Parser<'_>) -> Option<ElseWord> {
    let start = p.blanks_end(p.offset());
    let after = p.rest_in_reach(start);
    let word = after.strip_prefix('@').unwrap_or(after);
    let has_at = word.len() < after.len();
    let on_line = one_word_else_if(word);
    // One with no `@` may go on below its line, as an `else if` may.
    if let Some(name) = on_line.or_else(|| else_if_word(word).filter(|_| !has_at)) {
        let end = start + usize::from(has_at) + name.len();
        let is_whole = on_line.is_some() || parens_before_block(p, end).is_some();
        if is_whole && p.raw_token(usize::from(has_at)).0 == SyntaxKind::NAME {
            return Some(ElseWord::ElseIf);
        }
    }
    let after_word = word.strip_prefix("else")?;
    let is_else = match p.raw_token(0).0 {
        SyntaxKind::KW_ELSE => true,
        SyntaxKind::AT => p.raw_token(1).0 == SyntaxKind::KW_ELSE && ends_at_keyword(after_word),
        _ => false,
    };
    is_else.then_some(ElseWord::Else)
}

/// Eats the `word` that [`else_after_block`] found, and reports what's wrong with it, unless that `is_said`:
/// its `@`, another language's word, or the `if` it lacks. Missing braces are for the reader of the block.
fn eat_else(p: &mut Parser<'_>, word: ElseWord, is_said: bool) -> AfterElse {
    let has_at = p.raw_token(0).0 == SyntaxKind::AT;
    let mut written = p.current_range().cover(p.nth_range(usize::from(has_at)));
    let place = if has_at {
        Place::MarkupWord
    } else {
        Place::Statement
    };
    if word == ElseWord::ElseIf {
        if !is_said {
            p.error_of_word(&p.text()[written], place, written);
        }
        let err = p.start();
        p.eat(SyntaxKind::AT);
        p.bump(); // `elseif`
        err.complete(p, SyntaxKind::ERROR);
        return AfterElse::If(IfHead::OneWord);
    }
    p.eat(SyntaxKind::AT);
    p.bump(); // `else`
    let has_if = p.at(SyntaxKind::KW_IF);
    if has_at && !is_said {
        let row = if has_if { "@else if" } else { "@else" };
        if has_if {
            written = written.cover(p.current_range());
        }
        p.error_of_word(row, place, written);
    }
    if p.at(SyntaxKind::L_BRACE) {
        return AfterElse::Block;
    }
    if has_if || stmt::stray_at_keyword(p) == Some(SyntaxKind::KW_IF) {
        return AfterElse::If(IfHead::Code);
    }
    if let Some(without_if) = stmt::WithoutIf::at(p) {
        if !is_said {
            without_if.report(p);
        }
        return AfterElse::If(IfHead::OneWord);
    }
    AfterElse::Content
}

/// An `@else` that follows no `@if` block: one error node with its block. Starts at its
/// `@`, in `Mode::Content`, and leaves `Mode::Code`.
pub(super) fn parse_stray_at_else(p: &mut Parser<'_>) {
    let err_m = p.start();
    p.switch_mode(Mode::Code);
    let written = p.current_range().cover(p.nth_range(1));
    p.error_at(S075::WithAnAtSign {}, written);
    p.bump(); // `@`
    p.bump(); // `else`
    if p.at(SyntaxKind::L_BRACE) {
        stmt::parse_block(p);
    }
    err_m.complete(p, SyntaxKind::ERROR);
}
