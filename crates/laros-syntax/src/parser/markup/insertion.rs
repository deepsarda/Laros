//! `@{ … }` in markup, in content and as an attribute's value, and where one left open ends
//! (Language specification → Markup → Inserting values).

use laros_base::TextRange;
use laros_diagnostics::messages::S021;

use crate::SyntaxKind;
use crate::lexer::{Mode, starts_at_keyword, starts_tag_in_code};
use crate::parser::ahead::{code_at, is_tag_after_lt};
use crate::parser::{ClosingTags, HoleEnd, Marker, Nest, Parser, stmt};

use super::next_attribute::attributes_at;

/// Where an `@{ }` in markup stands. It may run to its `}` across lines, but in a quoted attribute
/// value on its own line only, as an `@{ }` in a string does (Language specification → Lexical
/// structure → Literals → Strings; Compiler → 10. The front end → The lexers → How one mode is
/// built).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum InsertionIn {
    Content,
    /// It's an attribute's value.
    Tag,
    QuotedValue,
}

/// Parses an `@{ … }` insertion in markup, switching to `Mode::Code` inside and restoring
/// the caller's mode afterward.
///
/// **Its code ends at its `}`.** One left open ends at a closing tag that belongs to the markup around it,
/// in a tag [where the tag goes on](end_before_tag_goes_on), and in a quoted value [before its
/// quote](Parser::end_of_hole_left_open) or with its line. The missing `}` is the one error of its line,
/// and a one-line hole that broke off after an error inside it gets none of its own: it's the same slip
/// (Compiler → 10. The front end → The lexers → How one mode is built).
pub(super) fn parse_insertion(p: &mut Parser<'_>, place: InsertionIn) -> HoleEnd {
    let caller_mode = p.mode();
    let end = p.nested(Nest::Block, |p| {
        let m = p.start();
        let open_range = p.current_range();
        p.bump(); // `@{`
        let code = p.start();
        let (left_open_end, closing_tags) = match place {
            InsertionIn::Content => (None, ClosingTags::OrMisspelt),
            // One in a start tag, whose element isn't open yet, is most likely that element's.
            InsertionIn::Tag => (end_before_tag_goes_on(p), ClosingTags::Every),
            InsertionIn::QuotedValue => (p.end_of_hole_left_open(p.offset()), ClosingTags::Every),
        };
        let parse_code = |p: &mut Parser<'_>| parse_insertion_code(p, closing_tags);
        let end = if let Some(end) = left_open_end {
            p.hole_left_open(end, |p| {
                parse_code(p);
            });
            HoleEnd::TagGoesOn
        } else if place == InsertionIn::QuotedValue {
            p.one_line_hole(parse_code)
        } else {
            parse_code(p)
        };
        if end == HoleEnd::Closed {
            code.abandon(p);
        } else {
            report_left_open(p, place, open_range, caller_mode, code);
        }
        m.complete(p, SyntaxKind::INSERTION_EXPR);
        end
    });
    p.switch_mode(caller_mode);
    // An over-deep insertion is one error node through its `}` already.
    end.unwrap_or(HoleEnd::Closed)
}

/// Reports that the `@{` at `open`, in text read in the mode `around`, is never closed. What it took as `code` was
/// most likely the page's text, so its error speaks for all of that below its line.
fn report_left_open(
    p: &mut Parser<'_>,
    place: InsertionIn,
    open: TextRange,
    around: Mode,
    code: Marker,
) {
    if place == InsertionIn::QuotedValue {
        code.abandon(p);
        return p.report_cut_hole(open, around);
    }
    let after = p.current_token_start();
    if place == InsertionIn::Content && p.closing_tag_at(after).is_none() {
        // It took the closing tag of the element around it, if there's one.
        p.note_wrong_close();
    }
    p.report_unclosed(S021::Value {}, open);
    p.offer_hole_as_text(open, around);
    code.leave_to_last_error(p);
}

/// The code of an `@{ }` and its `}`, from after the `@{`: zero or more statements, then a final
/// value. `closing_tags` end it.
fn parse_insertion_code(p: &mut Parser<'_>, closing_tags: ClosingTags) -> HoleEnd {
    p.switch_mode(Mode::Code);
    let ctx = p.ctx().insertion(closing_tags);
    p.with_ctx(ctx, |p| {
        stmt::parse_stmt_list(p, SyntaxKind::R_BRACE, stmt::StmtList::Insertion);
        if p.eat(SyntaxKind::R_BRACE) {
            HoleEnd::Closed
        } else if p.at_hole_end() {
            HoleEnd::CutAtLine
        } else {
            HoleEnd::Open
        }
    })
}

/// Where the code at the cursor ends, that of an attribute's `@{`, when it's certainly left open and its tag
/// goes on: before [another attribute](attributes_at) or the tag's `/>`, or before its `>` with markup behind
/// it, on the line where the code starts or at the start of the next. No code holds one outside of its brackets.
fn end_before_tag_goes_on(p: &Parser<'_>) -> Option<usize> {
    let text = p.text_in_reach();
    let mut end = p.offset();
    // Whether each bracket opened since is a brace.
    let mut open = Vec::new();
    loop {
        let token = code_at(p, end);
        if open.is_empty() {
            let attributes = attributes_at(text, token.start, true);
            if attributes.in_a_tag {
                return Some(end);
            }
            // What looks like an attribute without a tag's end behind it is code: `string x="b"; x`.
            if attributes.end > token.start {
                return None;
            }
        }
        if token.break_before && end > p.offset() {
            return None;
        }
        match token.kind {
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => open.push(false),
            SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => open.push(true),
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET => {
                open.pop_if(|is_brace| !*is_brace);
            }
            // With no other brace open, it's the insertion's own.
            SyntaxKind::R_BRACE => open.truncate(open.iter().rposition(|&is_brace| is_brace)?),
            SyntaxKind::GT if open.is_empty() => {
                return starts_markup(text[token.end..].trim_start()).then_some(end);
            }
            SyntaxKind::LT if is_tag_after_lt(p, token.end) => return None,
            SyntaxKind::STRING_OPEN | SyntaxKind::EOF => return None,
            _ => {}
        }
        end = token.end;
    }
}

/// Whether the text `next` starts what only markup can hold.
fn starts_markup(next: &str) -> bool {
    next.starts_with("</")
        || (next.starts_with('<') && starts_tag_in_code(next, 0))
        || starts_at_keyword(next, 0)
}
