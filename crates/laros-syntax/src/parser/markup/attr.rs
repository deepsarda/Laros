//! An attribute of a start tag: `name="text"`, `name=@{expr}`, a bare `name`, and a value written
//! any other way, which is refused as one (Language specification → Markup → Attributes).

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S021};

use crate::SyntaxKind;
use crate::lexer::{Mode, quoted_word_end, range_usize, refused_comment_end};
use crate::parser::{HoleEnd, Parser};

use super::bare_value::{BareValue, at_root_path, comment_end, rest_in_brackets};
use super::foreign_attr::report_foreign_name;
use super::insertion::{InsertionIn, parse_insertion};
use super::names_in_braces::{names_in, report_names_in_value};
use super::next_attribute::starts_with_name;
use super::quoted_value::{QuotedValue, ValuePart};
use super::refused_value::{RefusedValue, report_refused_value};

/// How an attribute ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AttrEnd {
    /// Read whole, as one Laros has.
    Read,
    /// With a value that's reported, after which the tag goes on: no Laros value (`S120`), or an
    /// `@{` left open before the rest of the tag (`S021`).
    Refused,
    /// With no value after its `=`, reported (`S065`).
    Missing,
    /// Where a line does, inside its value, whose error is reported: a quoted value or a hole
    /// left open there swallowed the rest of the line, the tag's `>` included.
    CutAtLine,
}

/// One attribute of the tag named `tag`, at its name.
pub(super) fn parse_tag_attribute(p: &mut Parser<'_>, tag: &str) -> AttrEnd {
    let m = p.start();
    let name = p.current_range();
    p.bump(); // ATTR_NAME
    let end = if p.eat(SyntaxKind::EQ) {
        parse_attr_value(p, tag, name)
    } else {
        AttrEnd::Read
    };
    m.complete(p, SyntaxKind::TAG_ATTRIBUTE);
    end
}

/// The value after the `=` of the attribute at `name`, on the tag `tag`.
fn parse_attr_value(p: &mut Parser<'_>, tag: &str, name: TextRange) -> AttrEnd {
    let equals = p.last_token_range().unwrap_or_default();
    // `src=//cdn.example.com/a.png` holds no comment. A `/* … */` is one, before the value it
    // comes with, and with none it's what stands in the value's place.
    let written = p.rest_in_reach(p.offset());
    let rest = written.trim_start_matches([' ', '\t']);
    let start = p.offset() + written.len() - rest.len();
    if written.starts_with("//") || (rest.starts_with("/*") && !is_comment_before_value(p, start)) {
        p.bump_blanks_to(start);
        return parse_refused_value(p, tag, name);
    }
    match p.current() {
        SyntaxKind::STRING_OPEN => return parse_quoted_value(p, name),
        SyntaxKind::AT_BRACE => {
            let val = p.start();
            let hole = parse_insertion(p, InsertionIn::Tag);
            p.switch_mode(Mode::Tag);
            val.complete(p, SyntaxKind::ATTR_VALUE_HOLE);
            return match hole {
                HoleEnd::Closed => AttrEnd::Read,
                HoleEnd::TagGoesOn => AttrEnd::Refused,
                HoleEnd::CutAtLine | HoleEnd::Open => AttrEnd::CutAtLine,
            };
        }
        // What starts the next line is none of its (Compiler → 10. The front end → The parser →
        // Recovery, rule 3).
        _ if p.current_break_before() || p.at(SyntaxKind::EOF) => {
            p.error_missing_above("=", NoteId::MissingValue);
            p.fix_by_taking_out(equals);
        }
        // In `title= class="a"`, the name behind the space is the next attribute's.
        SyntaxKind::ATTR_NAME if start > p.offset() && starts_with_name(rest) => {
            p.error_missing("=", NoteId::MissingValue);
            p.fix_by_taking_out(equals);
        }
        SyntaxKind::SLASH_GT if at_root_path(p, tag) => return parse_refused_value(p, tag, name),
        SyntaxKind::GT | SyntaxKind::SLASH_GT | SyntaxKind::LT | SyntaxKind::LT_SLASH => {
            p.error_missing("=", NoteId::MissingValue);
            p.fix_by_taking_out(equals);
        }
        _ => return parse_refused_value(p, tag, name),
    }
    AttrEnd::Missing
}

/// Whether the `/*` at byte `at` is a comment before an attribute's value, as in `a=/* b */"c"`, and
/// not what stands in its place. In a one-line hole, one left open is: it hides the rest of the
/// hole's line, and so whatever value was to come (Compiler → 10. The front end → The parser →
/// Recovery, rule 3).
///
/// It's told from the text, as far as the comments there go. A token would come with every `/*` on
/// the rest of the line, all of it read again for the next value: `a=/* a=/* a=/*`.
fn is_comment_before_value(p: &Parser<'_>, mut at: usize) -> bool {
    loop {
        let rest = p.rest_in_reach(at);
        if !rest.starts_with("/*") && !rest.starts_with("//") {
            return rest.starts_with('"') || rest.starts_with("@{");
        }
        let (end, is_certain) = refused_comment_end(p.text_in_reach(), at);
        if !is_certain {
            return p.in_one_line_hole();
        }
        at = p.blanks_end(end);
    }
}

/// `"…"`, read in `Mode::AttrText`, with its one-line `@{ }` holes. When it was left open, and so
/// broke off at its line's end, a hole that broke off with it has had the error, and the value gets
/// none of its own (Compiler → 10. The front end → The lexers → How one mode is built; Compiler →
/// 10. The front end → The parser → Recovery). A hole that closed says nothing of the value's end,
/// whatever is wrong in it. The value is that of the attribute at `name`.
fn parse_quoted_value(p: &mut Parser<'_>, name: TextRange) -> AttrEnd {
    let val = p.start();
    let open_range = p.current_range();
    let mut value = QuotedValue::opened_at(p, open_range.start().into());
    let mut hole_broke_off = false;
    let mut names = Vec::new();
    p.bump(); // `"`
    p.switch_mode(Mode::AttrText);
    let end = loop {
        match value.part(p) {
            ValuePart::Text(end) => {
                // Behind a hole that broke off, the text may be the rest of its code.
                if !hole_broke_off {
                    names.extend(names_in(p.text(), p.offset(), end));
                }
                p.bump_text_to(SyntaxKind::ATTR_TEXT, end);
            }
            ValuePart::Insertion => {
                let hole = parse_insertion(p, InsertionIn::QuotedValue);
                p.switch_mode(Mode::AttrText);
                hole_broke_off |= hole != HoleEnd::Closed;
                if hole == HoleEnd::CutAtLine {
                    p.bump_text_after_cut_hole(SyntaxKind::ATTR_TEXT, "\"");
                }
            }
            ValuePart::Close => {
                p.bump();
                let value = range_usize(open_range.start().into(), p.offset());
                report_names_in_value(p, name, value, &names);
                break AttrEnd::Read;
            }
            ValuePart::CutAtLine => {
                if !hole_broke_off {
                    p.error_at(S021::Attribute {}, open_range);
                }
                p.note_broken_string(open_range);
                break AttrEnd::CutAtLine;
            }
        }
    };
    p.switch_mode(Mode::Tag);
    val.complete(p, SyntaxKind::ATTR_VALUE_STR);
    end
}

/// A value written neither in double quotes nor as `@{ }`: one error node, with one error over the whole
/// value (Language specification → Markup → Attributes). Where the attribute's name is another language's
/// too, that's the error instead.
fn parse_refused_value(p: &mut Parser<'_>, tag: &str, name: TextRange) -> AttrEnd {
    let err = p.start();
    let (value, end) = read_refused_value(p, tag);
    if !report_foreign_name(p, tag, name, &value) {
        report_refused_value(p, tag, name, &value);
    }
    err.complete(p, SyntaxKind::ERROR);
    if end == AttrEnd::CutAtLine {
        p.note_broken_string(value.range());
    }
    end
}

/// Takes a refused value, and tells how the attribute ends with it. One in other quotes ends at its closing
/// quote. Any other ends as a [`BareValue`], with each `{…}` in it taken whole: JSX's `{() => { … }}` spans
/// lines as a handler's code does. What brackets left open on its line hold after that, up to where they
/// close on a later one, is taken too, and is no attribute with a mistake of its own.
pub(super) fn read_refused_value<'a>(p: &mut Parser<'a>, tag: &str) -> (RefusedValue<'a>, AttrEnd) {
    let rest = p.rest_in_reach(p.offset());
    if !(rest.starts_with("//") || rest.starts_with("/*")) {
        p.bump_trivia();
    }
    let start = p.offset();
    let mut value = RefusedValue::new(p.text(), start);
    // Whether it ends on its line, or at the close of its braces.
    let mut is_whole = true;
    if let Some(end) = quoted_word_end(p.text_in_reach(), start) {
        p.bump_text_to(SyntaxKind::ATTR_TEXT, end);
    } else {
        if let Some(end) = comment_end(p.text_in_reach(), start) {
            value.is_broken = true;
            p.bump_text_to(SyntaxKind::ATTR_TEXT, end);
        }
        let mut bare = BareValue::new(tag, start);
        loop {
            let end = bare.part_end(p, p.offset());
            p.bump_text_to(SyntaxKind::ATTR_TEXT, end);
            let braces = p.offset();
            if !matches!(p.text().as_bytes().get(braces), Some(b'{' | b'@')) {
                break;
            }
            is_whole = p.skip_jsx_braces();
            if !is_whole {
                break;
            }
            value.braces.push((braces, p.offset()));
        }
        value.is_broken |= !is_whole || bare.left_open;
    }
    value.end = p.offset();
    p.cover(value.range());
    if !is_whole {
        return (value, AttrEnd::CutAtLine);
    }
    // Only a bracket left open has more of the value behind it.
    let rest_end = rest_in_brackets(p.text_in_reach(), start, value.end);
    if let Some(rest_end) = rest_end.filter(|_| value.is_broken) {
        p.bump_text_to(SyntaxKind::ATTR_TEXT, rest_end);
    }
    (value, AttrEnd::Refused)
}
