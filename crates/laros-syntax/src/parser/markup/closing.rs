//! Closing tags: which element one closes, when its name is misspelt or it closes nothing, and
//! the elements left open where one further out closes (Language specification → Markup → Tags,
//! rule 5).

use laros_base::TextRange;
use laros_diagnostics::{
    Diagnostic, Edit, Message,
    messages::{S061, S082, S083, S122, S123},
    nearest_name,
};

use crate::SyntaxKind;
use crate::lexer::{Mode, range_usize, tag_name_len};
use crate::parser::{Missing, Parser};

use super::is_void_element;
use super::tag::{StartTag, TagEnd, bump_tag_name, one_name, take_tag_comment};

/// How the closing tag that closes an element names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) enum ClosingName {
    Right,
    /// Another way than the start tag does, or not at all: `</dvi>`, `</Div>` or `</>`.
    Wrong,
}

/// What a closing tag in an element's content does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Closes {
    /// It closes the element being read.
    This(ClosingName),
    /// It closes an element further out, which closes this one first.
    Outer,
    /// It closes nothing.
    Nothing,
}

/// The name of the closing tag at the cursor, at its `</` in `Mode::Tag`, and empty when it has none. On a
/// line below the `</`, only the name of an open element, or the innermost one's misspelt, is the tag's: any
/// other word there starts something else.
pub(in crate::parser) fn closing_name<'a>(p: &mut Parser<'a>) -> &'a str {
    if !p.at(SyntaxKind::LT_SLASH) || p.nth(1) != SyntaxKind::ATTR_NAME {
        return "";
    }
    let start = usize::from(p.nth_range(1).start());
    let name = p.tag_name_at(start);
    let is_the_tags =
        !p.nth_break_before(1) || p.has_open_element(name) || p.misspells_innermost_element(name);
    if is_the_tags { name } else { "" }
}

/// Takes the closing tag's `</` and the `name` [`closing_name`] gave it.
fn bump_closing_name(p: &mut Parser<'_>, name: &str) {
    p.bump(); // `</`
    if !name.is_empty() {
        bump_tag_name(p);
    }
}

/// What the closing tag at the cursor, at its `</` in `Mode::Tag`, closes: the innermost element
/// of its name. One that no open element has closes the innermost all the same when it's that
/// element's name misspelt, as "Did you mean" measures it, in another letter case, or left out
/// (Language specification → Markup → Tags, rule 5). Not when the element's own closing tag comes
/// next, as in `<tr>1</td></tr>`: that one's the element's, unless one of its name is open around
/// it too. Nor does a `</` with neither a name nor an end, as in `a </ b`. Only `</>` closes `<>`.
pub(super) fn what_closes(p: &mut Parser<'_>) -> Closes {
    let name = closing_name(p);
    let after = usize::from(p.current_range().end());
    let rest = p.rest_in_reach(after);
    let next_tag = rest.find('<').and_then(|at| rest[at..].strip_prefix("</"));
    let Some((inner, around)) = p.open_elements.split_last() else {
        return Closes::Nothing;
    };
    let own_close_follows = || {
        next_tag.is_some_and(|next| inner.is_closed_by(&next[..tag_name_len(next, 0)]))
            && around.iter().all(|open| open.name != inner.name)
    };
    if inner.is_closed_by(name) {
        return Closes::This(ClosingName::Right);
    }
    if !name.is_empty() && around.iter().any(|open| open.is_closed_by(name)) {
        return Closes::Outer;
    }
    let misspelt = !inner.name.is_empty()
        && !is_void_element(name)
        && misspells(name, &inner.name)
        && (!name.is_empty() || nameless_tag_ends(rest))
        && !own_close_follows();
    if misspelt && !p.expects_late_close(name) {
        Closes::This(ClosingName::Wrong)
    } else {
        Closes::Nothing
    }
}

/// Whether a closing tag with no name ends where `rest`, the text after its `</`, starts: with a `>`, or
/// because its line or the code block it's in ends there.
fn nameless_tag_ends(rest: &str) -> bool {
    let next = rest.trim_start_matches([' ', '\t']).chars().next();
    matches!(next, None | Some('\n' | '\r' | '>' | '}'))
}

/// Whether `written`, a closing tag's name, is most likely `name` written wrong: another letter
/// case, a name as close as "Did you mean" allows, none at all, or what no tag is named but was
/// meant to say it (`</svg:g>` for `<g>`).
pub(in crate::parser) fn misspells(written: &str, name: &str) -> bool {
    written.is_empty()
        || written.eq_ignore_ascii_case(name)
        || one_name(written) == name
        || nearest_name(written, [name]).is_some()
}

/// A closing tag in content that closes nothing, at its `</` in `Mode::Tag`.
pub(super) fn parse_stray_closing_tag_in_content(p: &mut Parser<'_>) {
    let name = closing_name(p);
    let late = p.take_late_close(name);
    if !late && !name.is_empty() && !is_void_element(name) {
        p.note_wrong_close();
    }
    parse_stray_closing_tag(p, late);
}

/// A closing tag that closes nothing, at its `</` in `Mode::Tag`: one error node, with one error
/// over it unless `reported`, as a [late close](super::open_element::LateCloses) is (Language
/// specification → Markup → Tags, rule 5; Compiler → 10. The front end → The parser → Recovery).
pub(super) fn parse_stray_closing_tag(p: &mut Parser<'_>, reported: bool) {
    let name = closing_name(p);
    let err = p.start();
    bump_closing_name(p, name);
    if !p.eat(SyntaxKind::GT) {
        take_tag_comment(p);
    }
    if let Some(range) = err.span(p) {
        p.cover(range);
        if !reported {
            report_stray_closing_tag(p, name, range);
        } else if name.is_empty() {
            p.close_group(range);
        }
    }
    err.complete(p, SyntaxKind::ERROR);
}

/// The error of the closing tag for `name` at `range`, which closes nothing.
fn report_stray_closing_tag(p: &mut Parser<'_>, name: &str, range: TextRange) {
    if name.is_empty() {
        p.error_with_fix(S061::NoName {}, range, "");
    } else if name == "br" {
        p.error_with_fix(S123::LineBreak {}, range, "<br>");
    } else if is_void_element(name) {
        p.error_with_fix(S123::HoldsNothing { name }, range, "");
    } else {
        // The start may be what's missing.
        p.error_with_unsafe_fix(S061::Named { name }, range, range, "");
    }
}

/// The error of the element `tag`, on top of [`Parser::open_elements`], whose content ended before
/// its closing tag. Where the closing tag of an element around it ended it, that's where the error stands
/// (Language specification → Markup → Tags). Its content starts at byte `content_from`.
///
/// An element whose start tag never ended has had its one error there, and so has one whose
/// [closing tag's error](OpenElement::close_reported) is another's.
pub(super) fn report_unclosed_element(p: &mut Parser<'_>, tag: &StartTag, content_from: usize) {
    let name = closing_name(p);
    let inside = p.open_elements.len().saturating_sub(1);
    let outer = p.open_elements[..inside]
        .iter()
        .rposition(|open| !name.is_empty() && open.is_closed_by(name));
    let reported = p
        .open_elements
        .last()
        .is_some_and(|open| open.close_reported);
    if let Some(at) = outer {
        p.open_elements[at].expect_late_close(&tag.name);
    }
    if tag.end == TagEnd::Unfinished || reported {
        p.note_unclosed(usize::from(tag.head.start()));
        return;
    }
    let error = match outer {
        Some(at) => closed_by_outer(p, tag, at),
        None => {
            let error = Diagnostic::new(S082 { name: &tag.name }, p.anchor(tag.head));
            let line_end = p.end_of_line_at(content_from).min(p.offset());
            let content = p.text()[content_from..line_end].trim_end();
            // Behind the `{` of an `@if`, it would stand in that one's block.
            if content.trim().is_empty() || content.ends_with('{') {
                error
            } else {
                error.with_edit(write_closing_tag(p, tag, content_from + content.len()))
            }
        }
    };
    p.record_unclosed(error, tag.head);
}

/// The error of the element `tag` at the closing tag at the cursor, which closes the one at `outer` in the
/// list of open elements, around it.
fn closed_by_outer(p: &mut Parser<'_>, tag: &StartTag, outer: usize) -> Diagnostic {
    let mut written = p.current_range().cover(p.nth_range(1));
    let is_whole = p.nth(2) == SyntaxKind::GT;
    if is_whole {
        written = written.cover(p.nth_range(2));
    }
    let around = &p.open_elements[outer];
    let own = format!("</{}>", tag.written);
    // As in `<p><b>Hi</p></b>`.
    let is_swapped = is_whole
        && outer + 2 == p.open_elements.len()
        && p.rest_in_reach(written.end().into()).starts_with(&own);
    let (name, outer) = (&tag.name, &around.name);
    let message: Message = if is_swapped {
        S083::WrongWayRound { name, outer }.into()
    } else {
        S083::StillOpen { name, outer }.into()
    };
    let edit = if is_swapped {
        let start = usize::from(written.start());
        let both = range_usize(start, usize::from(written.end()) + own.len());
        Edit::safe_replace(p.anchor(both), format!("{own}{}", &p.text()[written]))
    } else {
        write_closing_tag(p, tag, written.start().into())
    };
    Diagnostic::new(message, p.anchor(written)).with_edit(edit)
}

/// Writes the closing tag of the element `tag` at byte `at`. What it held was more, or less, for all one
/// can tell, so that's not safe.
fn write_closing_tag(p: &Parser<'_>, tag: &StartTag, at: usize) -> Edit {
    let place = p.anchor(range_usize(at, at));
    Edit::unsafe_replace(place, format!("</{}>", tag.written))
}

/// `</` TAG_NAME `>`, the closing tag of the element `name`, read in the mode `around` it. A
/// wrong name is its one error (`S122`), a `>` missing after it included.
pub(super) fn parse_end_tag(p: &mut Parser<'_>, name: &str, written: ClosingName, around: Mode) {
    let end_tag = p.start();
    let open = p.current_range();
    let closing = closing_name(p);
    bump_closing_name(p, closing);
    let wrong = written == ClosingName::Wrong;
    let closed = p.eat(SyntaxKind::GT);
    let range = end_tag.span(p).unwrap_or(open);
    if name.is_empty() {
        p.close_group(range);
    }
    if wrong {
        let message = S122 {
            name: closing,
            open: name,
        };
        p.cover(range);
        p.error_with_fix(message, range, format!("</{name}>"));
    } else if !closed {
        p.error_missing_expected(Missing::Sign(">"));
        p.fix_last_error_by_adding(">");
        if around != Mode::Code {
            take_tag_comment(p);
        }
    }
    end_tag.complete(p, SyntaxKind::END_TAG);
}
