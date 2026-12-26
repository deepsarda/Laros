//! `@for`, `@match` and `@catch` in markup content
//! (Language specification → Markup → Modes → Back to code with @). Each reads its header and
//! block in `Mode::Code`, and hands back `Mode::Content`. `@if` is in `if_chain`.

use laros_base::TextRange;
use laros_diagnostics::messages::S128;
use laros_diagnostics::words::{self, Place};

use super::incomplete::{needs_braces, read_header, report_no_braces, report_no_parens};
use super::svelte_tags;
use super::tag::one_name;
use crate::SyntaxKind;
use crate::lexer::{Mode, range_usize, starts_at_keyword};
use crate::parser::cursor::MarkupBlock;
use crate::parser::stmt::{LoopWord, parse_body_after};
use crate::parser::{HeaderEnd, Nest, Parser, decls, expected_found, expr, quoted, stmt, token};

/// Reports the word at the cursor, in content, if it's another language's, like the `@foreach` of a
/// `@foreach (…) {`: the lexer tells one, and what it's read as. Returns whether it is one.
pub(super) fn report_borrowed_word(p: &mut Parser<'_>) -> bool {
    let word = p.current_range();
    let written = &p.text()[word];
    let is_borrowed = words::row(written, Place::MarkupWord).is_some();
    if is_borrowed {
        p.error_of_word(written, Place::MarkupWord, word);
    }
    is_borrowed
}

pub(super) fn parse_markup_for(p: &mut Parser<'_>) {
    let m = p.start();
    let keyword = p.current_range();
    let is_said = report_borrowed_word(p); // a `@foreach`
    p.bump(); // `@for`
    p.switch_mode(Mode::Code);
    let has_parens = p.at(SyntaxKind::L_PAREN);
    if !is_said && !has_parens {
        report_no_parens(p, keyword, None);
    }
    let word = LoopWord {
        at: keyword,
        shows_tags: true,
        is_said: is_said || !has_parens,
    };
    let from = p.checkpoint();
    let header = stmt::parse_for_header(p, word);
    stmt::in_loop_from(p, from, |p| {
        parse_markup_body(p, keyword, header, |p| {
            svelte_tags::parse_block(p, MarkupBlock::For);
        });
    });
    p.switch_mode(Mode::Content);
    m.complete(p, SyntaxKind::MARKUP_FOR);
}

pub(super) fn parse_markup_match(p: &mut Parser<'_>) {
    let m = p.start();
    let keyword = p.current_range();
    let is_switch = report_borrowed_word(p);
    p.bump(); // `@match`
    p.switch_mode(Mode::Code);
    let header = read_header(p, keyword, |p| expr::parse_match_header(p, "@match"));
    if is_switch && p.at(SyntaxKind::L_BRACE) {
        // Its block holds the cases of another language, which the word's error stands for.
        let cases = p.start();
        stmt::skip_brackets(p);
        cases.complete(p, SyntaxKind::ERROR);
    } else {
        parse_markup_body(p, keyword, header, expr::parse_match_arm_block);
    }
    p.switch_mode(Mode::Content);
    m.complete(p, SyntaxKind::MARKUP_MATCH);
}

/// A `@catch` in content. Whether it's the last child of its `<Boundary>` shows only once that
/// ends, so `validate` checks it. In any other element it's out of place already.
pub(super) fn parse_markup_catch(p: &mut Parser<'_>) {
    let m = p.start();
    let keyword = p.current_range();
    let element = p.open_elements.last();
    let in_boundary = element.is_some_and(|open| is_boundary(&open.name));
    p.bump(); // `@catch`
    p.switch_mode(Mode::Code);
    if in_boundary {
        let header = read_header(p, keyword, |p| {
            p.keyword_paren_header("@catch", parse_catch_names)
        });
        parse_markup_body(p, keyword, header, stmt::parse_ui_body);
    } else {
        parse_misplaced_catch_header(p, keyword);
        parse_markup_body(p, keyword, HeaderEnd::Broken, stmt::parse_ui_body);
    }
    p.switch_mode(Mode::Content);
    m.complete(p, SyntaxKind::MARKUP_CATCH);
}

/// Whether the tag with this name, right or as it's written, is an error boundary's: the one element
/// that takes a `@catch`.
pub(crate) fn is_boundary(name: &str) -> bool {
    one_name(name) == "Boundary"
}

/// The parentheses of a `@catch` that stands where none may. Its place is its one mistake
/// (`S128`, at the `keyword` before the cursor): what the keyword, its parentheses or its braces
/// lack goes with it, and only what the block after them holds is still checked.
fn parse_misplaced_catch_header(p: &mut Parser<'_>, keyword: TextRange) {
    p.error_over(S128 {}, keyword);
    let header = p.checkpoint();
    let _ = p.keyword_paren_header("@catch", parse_catch_names);
    if let Some(header) = p.span_since(header) {
        p.cover(header);
    }
}

/// Whether code stands at `@catch`.
pub(crate) fn at_catch_in_code(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::AT) && p.nth_is_contiguous_with_prev(1) && p.nth_text(1) == "catch"
}

/// A `@catch` among a block's statements, where none may stand: one error at it, and its names
/// and block, whose own mistakes are still found, in an error node with it (Language specification
/// → Markup → Control flow → @catch, rule 1).
pub(crate) fn parse_catch_in_code(p: &mut Parser<'_>) {
    let m = p.start();
    let keyword = p.current_range().cover(p.nth_range(1));
    p.bump(); // `@`
    p.bump(); // `catch`
    parse_misplaced_catch_header(p, keyword);
    parse_body_after(p, HeaderEnd::Broken, stmt::parse_ui_body);
    m.complete(p, SyntaxKind::ERROR);
}

/// What a `@catch`'s parentheses hold: the failure's name and its context's (Language
/// specification → Markup → Control flow → @catch, rule 2).
pub(crate) const CATCH_NAMES: [SyntaxKind; 3] = [
    SyntaxKind::NAME_DEF,
    SyntaxKind::COMMA,
    SyntaxKind::NAME_DEF,
];

/// The names in a `@catch`'s parentheses, `err, ctx`, up to its `)`. Anything else there, like a
/// type before a name, a third name or none, goes in error nodes, and is one mistake over the
/// parentheses, which `validate` reports unless the `@catch` itself is out of place (`S127`). The
/// names that are there still name the failure and its context.
///
/// Only that error stands for what the parentheses hold. Where it isn't said, because they hold
/// nothing but the two names or have no `)`, a mistake in them has its own: a `$` after a name, or
/// a string left open, which took the `)`.
fn parse_catch_names(p: &mut Parser<'_>) {
    // Without its `(`, the keyword's own error stands for all that's wrong here.
    let header = p.nest.last().filter(|open| open.nest == Nest::Header);
    let open = header.map(|open| open.at);
    let mut parts = Vec::new();
    let mut names = 0;
    while !at_catch_names_end(p) {
        if p.is_type_then_value_ident() {
            let ty = p.start();
            decls::parse_type(p);
            ty.complete(p, SyntaxKind::ERROR);
            parts.push(SyntaxKind::ERROR);
        }
        if names < 2 && (p.at(SyntaxKind::NAME) || p.at_keyword_as_name()) {
            names += 1;
            decls::parse_name_def(p);
            parts.push(SyntaxKind::NAME_DEF);
        } else {
            let extra = p.start();
            p.skip_construct();
            extra.complete(p, SyntaxKind::ERROR);
            parts.push(SyntaxKind::ERROR);
        }
        if p.eat(SyntaxKind::COMMA) {
            parts.push(SyntaxKind::COMMA);
        }
    }
    let refused = open.filter(|_| p.at(SyntaxKind::R_PAREN) && parts != CATCH_NAMES);
    if let Some(open) = refused {
        let close = p.current_range();
        p.cover(open.cover(close));
    }
}

/// Where a `@catch`'s names end: at the `)`, or where one is missing.
fn at_catch_names_end(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::R_PAREN | SyntaxKind::L_BRACE | SyntaxKind::EOF
    ) || p.at_enclosing_close_bracket()
}

/// The `body` of the markup construct that starts with `keyword`, after its `header`. Where a comment
/// that isn't Laros's stands in place of its `{`, that's what the one error is at. An element there is its
/// body without the braces, and anything else is text.
pub(super) fn parse_markup_body(
    p: &mut Parser<'_>,
    keyword: TextRange,
    header: HeaderEnd,
    body: fn(&mut Parser<'_>),
) {
    let comment = if p.at(SyntaxKind::L_BRACE) {
        None
    } else {
        CommentForBlock::at_cursor(p)
    };
    let Some(comment) = comment else {
        let is_missing = header == HeaderEnd::Closed && !p.at(SyntaxKind::L_BRACE);
        if is_missing && let Some(message) = needs_braces(&p.text()[keyword]) {
            stmt::Bodies::parse_in_page_text(p, keyword, message);
        } else if !(is_missing && report_no_braces(p, keyword)) {
            parse_body_after(p, header, body);
        }
        return;
    };
    // One that takes the rest of the file with it has its own error, which stands for this one.
    let hides_the_rest = comment.holds_construct() && !comment.ends;
    if header == HeaderEnd::Closed && !hides_the_rest {
        let opener = range_usize(comment.start, comment.start + "/*".len());
        let found = quoted(p.quote(opener));
        p.error_at(expected_found(token("{"), found, false), opener);
    }
    comment.skip(p);
}

/// Takes the comment that isn't Laros's at the cursor, where a construct has no block and its
/// error is said, if it's to be kept as one ([`CommentForBlock::skip`]).
pub(super) fn skip_comment_for_block(p: &mut Parser<'_>) {
    if let Some(comment) = CommentForBlock::at_cursor(p) {
        comment.skip(p);
    }
}

/// A `/* … */` or a `//` where a construct's `{` is missing. The code that looks for the `{` reads
/// it as a comment, and the markup that goes on after the construct as text.
#[derive(Debug)]
struct CommentForBlock<'a> {
    start: usize,
    text: &'a str,
    /// It ends before the file does: a `/*` with no `*/` takes the rest of it.
    ends: bool,
}

impl<'a> CommentForBlock<'a> {
    fn at_cursor(p: &Parser<'a>) -> Option<Self> {
        let blanks = p.rest_in_reach(p.offset());
        let rest = blanks.trim_start();
        let start = p.text_end() - rest.len();
        let end = if rest.starts_with("/*") {
            rest.find("*/").map(|at| at + "*/".len())
        } else if rest.starts_with("//") {
            Some(rest.find('\n').unwrap_or(rest.len()))
        } else {
            return None;
        };
        Some(Self {
            start,
            text: &rest[..end.unwrap_or(rest.len())],
            ends: end.is_some(),
        })
    }

    fn holds_construct(&self) -> bool {
        let mut at_signs = self.text.match_indices('@');
        at_signs.any(|(at, _)| starts_at_keyword(self.text, at))
    }

    /// Takes one that holds another construct as a comment: were it content, that construct would
    /// read the rest of it again, and so on, for each in it. Any other is left to be text, as
    /// whatever else follows a header with no block is.
    ///
    /// With a `/*` below that's never closed, and has the header's mistake, everything up to the
    /// file's end is comments, each with its error ([`Parser::switch_mode`]).
    fn skip(&self, p: &mut Parser<'_>) {
        if !self.holds_construct() || p.left_to_waiting_comment() {
            return;
        }
        let end = self.start + self.text.len();
        p.bump_trivia_before(end);
        if self.ends {
            p.cover(range_usize(self.start, end));
        }
    }
}
