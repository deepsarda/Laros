//! Markup elements, attributes and insertions (`@{ }`) (Language specification → Markup;
//! Compiler → 10. The front end → The parser → Where the grammar alone can't choose). `@if`,
//! `@for`, `@match` and `@catch` are in [`control`] and [`if_chain`], closing tags in [`closing`],
//! and what's known of the elements they close in [`open_element`].

mod attr;
mod bare_value;
mod braces;
mod closing;
mod control;
mod foreign_attr;
mod forms_in_braces;
mod if_chain;
mod incomplete;
mod insertion;
mod insertion_end;
mod names_in_braces;
mod next_attribute;
mod open_element;
mod quoted_value;
mod refused_value;
mod svelte_tags;
mod tag;
mod tag_in_code;

use laros_base::TextRange;
use laros_diagnostics::messages::S079;

use crate::SyntaxKind;
use crate::lexer::{Mode, ends_at_keyword, escape_len, one_word_else_if};
use crate::parser::{CompletedMarker, Nest, Parser};

pub(crate) use self::bare_value::ClosedBrackets;
pub(super) use self::bare_value::{BareValue, at_root_path};
use self::braces::TextBraces;
use self::closing::{
    Closes, parse_end_tag, parse_stray_closing_tag_in_content, report_unclosed_element, what_closes,
};
pub(super) use self::closing::{ClosingName, closing_name, misspells};
pub(crate) use self::control::{CATCH_NAMES, at_catch_in_code, is_boundary, parse_catch_in_code};
pub(super) use self::if_chain::{ElseWord, else_after_block};
use self::insertion::{InsertionIn, parse_insertion};
pub(crate) use self::open_element::{LateCloses, OpenElement};
pub(super) use self::quoted_value::{QuoteBelow, QuotedValue, ValuePart, may_end_quoted_value};
pub(super) use self::svelte_tags::{at_svelte_close, eat_svelte_close, eat_svelte_else};
use self::tag::parse_start_tag;
pub(super) use self::tag::{TagEnd, unfinished_at};
pub(crate) use self::tag_in_code::{CutBrackets, parse_closing_tag_in_code};

/// The 13 HTML void elements (Language specification → Markup → Tags).
const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

pub(crate) fn is_void_element(name: &str) -> bool {
    VOID_ELEMENTS.contains(&name)
}

/// Whether the tag named `tag` shows a component, whose attributes are its parameters.
pub(super) fn is_component(tag: &str) -> bool {
    tag.starts_with(|c: char| c.is_ascii_uppercase())
}

/// Parses an HTML/component element `<tag ...>...</tag>` or `<tag ... />`, one level of
/// nesting deep. Restores the caller's lexer [`Mode`] before returning.
pub(crate) fn parse_element(p: &mut Parser<'_>) -> CompletedMarker {
    p.nested_node(Nest::Element, parse_element_inner)
}

fn parse_element_inner(p: &mut Parser<'_>) -> CompletedMarker {
    let caller_mode = p.mode();
    if caller_mode == Mode::Code {
        p.bump_trivia();
    }
    let elem = p.start();

    p.switch_mode(Mode::Tag);
    let open_offset = p.current_token_start();
    let tag = parse_start_tag(p);

    if tag.end == TagEnd::Closed || is_void_element(&tag.name) {
        p.switch_mode(caller_mode);
        p.last_token_can_end_stmt = true;
        p.note_tag_end();
        return elem.complete(p, SyntaxKind::ELEMENT);
    }

    let content_from = p.offset();
    // Parse element content until matching `</tag_name>` (or outer closing tag / EOF).
    p.open_elements.push(OpenElement::new(&tag, open_offset));
    p.switch_mode(Mode::Content);

    let content = p.start();
    let closing = parse_content_until(p, Some(open_offset));
    let close_offset = p.current_token_start();

    if let Some(written) = closing {
        // `<p></p>` has a content too, with nothing in it.
        content.complete(p, SyntaxKind::CONTENT);
        p.note_close(open_offset, close_offset);
        parse_end_tag(p, &tag.name, written, caller_mode);
    } else {
        // Nothing closed it, so a content that wasn't written gets no node: `<p` at the end of
        // a file is a start tag and no more.
        content.complete_unless_empty(p, SyntaxKind::CONTENT);
        report_unclosed_element(p, &tag, content_from);
    }
    p.switch_mode(caller_mode);
    if closing.is_some() && caller_mode == Mode::Code {
        p.take_cut_closes(close_offset);
    }
    p.leave_element(caller_mode);

    p.last_token_can_end_stmt = true;
    if closing.is_some() {
        p.note_tag_end();
    }
    elem.complete(p, SyntaxKind::ELEMENT)
}

/// Parses element content children until EOF, the closing tag of the element being read, or that
/// of an element around it. `element` is where the `<` of the one being read stands, if any.
///
/// Returns how the closing tag names the element when it closes it, leaving the parser in
/// `Mode::Tag` positioned at `</` so the caller emits `END_TAG` as a direct child of `ELEMENT`.
pub(crate) fn parse_content_until(
    p: &mut Parser<'_>,
    element: Option<usize>,
) -> Option<ClosingName> {
    let mut braces = TextBraces::new(p);
    loop {
        p.switch_mode(Mode::Content);

        if let Some(open_off) = element
            && p.should_close_suspect_by_indent(open_off, SyntaxKind::LT_SLASH)
        {
            return None;
        }

        match p.current() {
            SyntaxKind::EOF => {
                // Content mode returns EOF at the end of the text OR at `<tag` / `</tag` / `<>`.
                // First flush any leading comments before switching to Tag mode.
                p.bump();
                p.switch_mode(Mode::Tag);
                if p.at(SyntaxKind::EOF) {
                    if element.is_none() {
                        braces.report(p);
                    }
                    return None;
                } else if p.at(SyntaxKind::LT_SLASH) {
                    match what_closes(p) {
                        Closes::This(written) => {
                            braces.report(p);
                            return Some(written);
                        }
                        Closes::Outer => return None,
                        Closes::Nothing => parse_stray_closing_tag_in_content(p),
                    }
                } else if p.at(SyntaxKind::LT) && p.nth(1) == SyntaxKind::GT {
                    parse_nameless_tag(p);
                } else if p.at(SyntaxKind::LT) {
                    let _ = parse_element(p);
                } else {
                    // Defensive fallback: consume unexpected token so we never loop infinitely.
                    let range = p.current_range();
                    let found = p.quote(range);
                    p.error_bump(S079 { found });
                }
            }
            SyntaxKind::MARKUP_TEXT => {
                if let Some(open_off) = element
                    && (split_text_before_block_close(p, open_off)
                        || p.try_split_markup_text_for_suspect(open_off))
                {
                    return None;
                }
                let starts_no_tag = p.current_text() == "<";
                let text = p.current_range();
                if let Some(comment) = braces.comment_in(p, text) {
                    p.bump_trivia();
                    if text.start() < comment.start() {
                        p.bump_text_to(SyntaxKind::MARKUP_TEXT, comment.start().into());
                        braces.read(p.text(), TextRange::new(text.start(), comment.start()));
                    }
                    p.bump_text_to(SyntaxKind::MARKUP_TEXT, comment.end().into());
                    braces.read_comment(comment);
                    continue;
                }
                p.bump();
                braces.read(p.text(), text);
                if starts_no_tag {
                    expect_close_of_no_tag(p);
                }
            }
            SyntaxKind::AT_BRACE if p.current_text() == "${" && braces.is_code() => {
                let sign = p.current_range();
                p.bump_trivia();
                p.bump_text_to(SyntaxKind::MARKUP_TEXT, sign.end().into());
            }
            SyntaxKind::AT_BRACE => {
                parse_insertion(p, InsertionIn::Content);
            }
            SyntaxKind::AT_IF => if_chain::parse_markup_if(p),
            SyntaxKind::AT => if_chain::parse_stray_at_else(p),
            SyntaxKind::AT_FOR => control::parse_markup_for(p),
            SyntaxKind::AT_MATCH => control::parse_markup_match(p),
            SyntaxKind::AT_CATCH => control::parse_markup_catch(p),
            _ => p.bump(),
        }
    }
}

/// After a `<` in content that starts no tag, which has its error: a closing tag for the word it
/// stands before, as in `<1a>x</1a>`, is part of the same mistake.
fn expect_close_of_no_tag(p: &mut Parser<'_>) {
    let rest = p.rest_in_reach(p.offset());
    let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '/'));
    let word = &rest[..end.unwrap_or(rest.len())];
    if !word.is_empty() {
        p.expect_late_close(word);
    }
}

/// `<>`, which JSX opens a group of children with: one error node with one error. The children it holds are
/// the element's around it, and its `</>` is part of the same mistake.
fn parse_nameless_tag(p: &mut Parser<'_>) {
    let err = p.start();
    p.bump(); // `<`
    p.bump(); // `>`
    if let Some(range) = err.span(p) {
        p.report_group(range);
    }
    err.complete(p, SyntaxKind::ERROR);
    p.expect_late_close("");
}

/// In `<div>@if (x) { <b>y }</div>`, the `}` after `y` closes the block, though to the `<b>` left
/// open there it's text: only the block's code can hold what follows. At such text, takes what's
/// before the `}` and returns `true`: the element ends there, with its one error, and the block
/// closes as it would have (Compiler → 10. The front end → The parser → Recovery, rule 2: a
/// bracket is never swallowed).
///
/// The `}` closes a block for certain when another closing tag was typed in place of the
/// element's own (`{ <b>3</i> } c`), when the closing tag right after the text is an element's
/// that's open around the block, and, in the second parse, on the line that a block opened on
/// around an element never closed.
fn split_text_before_block_close(p: &mut Parser<'_>, open_offset: usize) -> bool {
    let range = p.current_range();
    let text = &p.text()[range];
    if !text.contains('}') || escape_len(p.text(), range.start().into()).is_some() {
        return false;
    }
    let end = usize::from(range.end());
    let (line, below) = text.split_once('\n').unwrap_or((text, ""));
    let kept = if lost_its_closing_tag_in_a_block(p, end) {
        before_first_close(text)
    } else {
        let blocks = blocks_a_closing_tag_ends(p, end);
        before_closes_of_blocks(text, blocks).or_else(|| {
            let on_its_line = stands_in_a_block_on_its_line(p, open_offset, below);
            let line = on_its_line.then_some(line)?;
            before_closes_of_blocks(line, 1).or_else(|| before_first_close(line))
        })
    };
    let Some(kept) = kept else {
        return false;
    };
    p.bump_prefix(SyntaxKind::MARKUP_TEXT, kept.trim_end().len());
    true
}

/// The part of `text` before the first `}` that no `{` in it opens.
fn before_first_close(text: &str) -> Option<&str> {
    let mut open = 0_usize;
    let close = text.bytes().position(|byte| {
        match byte {
            b'{' => open += 1,
            b'}' if open == 0 => return true,
            b'}' => open -= 1,
            _ => {}
        }
        false
    });
    close.map(|at| &text[..at])
}

/// The part of `text`, in which up to `count` blocks close, before the first `}` that closes one:
/// where an `else` goes on after them, as in `3 } else { c }`, and otherwise at its end.
fn before_closes_of_blocks(text: &str, count: usize) -> Option<&str> {
    let before_else = before_first_close(text).filter(|kept| {
        let mut after = &text[kept.len()..];
        for _ in 0..count {
            after = after.strip_prefix('}').unwrap_or(after).trim_start();
        }
        starts_else_branch(after)
    });
    before_else.or_else(|| before_last_closes(text, count))
}

/// Whether `text` starts with an `else` and what goes on after one: its block, or an `if`. The
/// `elseif (b) {` of another language is one too.
fn starts_else_branch(text: &str) -> bool {
    let is_own = text.strip_prefix("else").is_some_and(|after| {
        let branch = after.trim_start();
        let nested = branch.strip_prefix("if").is_some_and(ends_at_keyword);
        branch.starts_with('{') || (nested && branch.len() < after.len())
    });
    is_own || one_word_else_if(text).is_some()
}

/// The part of `text` before the `}` that ends it, or before as many in a row, up to `count`.
fn before_last_closes(text: &str, count: usize) -> Option<&str> {
    let mut kept = None;
    for _ in 0..count {
        match kept.unwrap_or(text).trim_end().strip_suffix('}') {
            Some(before) => kept = Some(before),
            None => break,
        }
    }
    kept
}

/// Whether the element being read stands directly in a block and holds another closing tag typed
/// in place of its own, which doesn't come at byte `at` after all.
fn lost_its_closing_tag_in_a_block(p: &Parser<'_>, at: usize) -> bool {
    let around = p.nest.len().checked_sub(2).map(|at| p.nest[at].nest);
    let element = p.open_elements.last();
    let element = element.filter(|element| element.wrongly_closed && around == Some(Nest::Block));
    element.is_some_and(|element| {
        let close = p.closing_tag_at(at);
        !close.is_some_and(|name| element.is_closed_by(name))
    })
}

/// How many code blocks stand between the element being read and the one that the closing tag at
/// byte `at` closes, when it's one further out with nothing else between them.
fn blocks_a_closing_tag_ends(p: &Parser<'_>, at: usize) -> usize {
    let Some(close) = p.closing_tag_at(at) else {
        return 0;
    };
    if close.is_empty() {
        return 0;
    }
    let outer = p
        .open_elements
        .iter()
        .rposition(|open| open.is_closed_by(close));
    let inner = p.open_elements.len().saturating_sub(1);
    let Some(outer) = outer.filter(|&outer| outer < inner) else {
        return 0;
    };
    let mut elements_between = p.open_elements.len() - outer;
    let mut blocks = 0;
    for open in p.nest.iter().rev() {
        match open.nest {
            Nest::Element => elements_between -= 1,
            Nest::Block => blocks += 1,
            Nest::Paren
            | Nest::Header
            | Nest::Bracket
            | Nest::Map
            | Nest::Fields
            | Nest::TypeArgs => return 0,
        }
        if elements_between == 0 {
            break;
        }
    }
    blocks
}

/// Whether, in the second parse, the element that opens at `open_offset` is one never closed that
/// stands directly in a block opened on its line, and `below`, the text on the lines after,
/// doesn't hold a `}` for each block open around it.
fn stands_in_a_block_on_its_line(p: &Parser<'_>, open_offset: usize, below: &str) -> bool {
    let never_closed = p
        .indent_recovery
        .as_ref()
        .is_some_and(|plan| plan.suspects.binary_search(&open_offset).is_ok());
    let around = p.nest.len().checked_sub(2).map(|at| &p.nest[at]);
    let blocks = p.nest.iter().filter(|open| open.nest == Nest::Block);
    never_closed
        && below.matches('}').count() < blocks.count()
        && around.is_some_and(|open| {
            let opened = usize::from(open.at.start());
            open.nest == Nest::Block && !p.text()[opened..open_offset].contains('\n')
        })
}
