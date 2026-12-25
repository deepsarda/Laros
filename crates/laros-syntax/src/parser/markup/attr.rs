//! An attribute of a start tag: `name="text"`, `name=@{expr}`, a bare `name`, and a value written
//! any other way, which is refused as one (Language specification → Markup → Attributes).

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::{CommentEnd, Mode, quoted_word_end, range_usize, refused_comment_end};
use crate::parser::{HoleEnd, Parser};

use super::attr_fix::{Value, written_right};
use super::bare_value::{BareValue, at_root_path, comment_end, rest_in_brackets};
use super::braces::{names_in, report_names_in_value};
use super::insertion::{InsertionIn, parse_insertion};
use super::quoted_value::{QuotedValue, ValuePart};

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
    let name = p.current_text();
    p.bump(); // ATTR_NAME
    let end = if p.eat(SyntaxKind::EQ) {
        parse_attr_value(p, tag, name)
    } else {
        AttrEnd::Read
    };
    m.complete(p, SyntaxKind::TAG_ATTRIBUTE);
    end
}

/// The value after the `=` of the attribute `name`, on the tag `tag`.
fn parse_attr_value(p: &mut Parser<'_>, tag: &str, name: &str) -> AttrEnd {
    // `src=//cdn.example.com/a.png` holds no comment. A `/* … */` is one, before the value it
    // comes with, and with none it's what stands in the value's place.
    let text = p.text_in_reach();
    let rest = text[p.offset()..].trim_start_matches([' ', '\t']);
    let start = text.len() - rest.len();
    if text[p.offset()..].starts_with("//")
        || (rest.starts_with("/*") && !is_comment_before_value(p, start))
    {
        p.bump_blanks_to(start);
        return parse_refused_value(p, tag, name);
    }
    let missing_at = match p.current() {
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
        // At its line's end, the error stands right after the `=`, never at whatever starts the
        // next line (Compiler → 10. The front end → The parser → Recovery, rule 3).
        _ if p.current_break_before() || p.at(SyntaxKind::EOF) => {
            range_usize(p.offset(), p.offset())
        }
        SyntaxKind::SLASH_GT if at_root_path(p, tag) => return parse_refused_value(p, tag, name),
        SyntaxKind::GT | SyntaxKind::SLASH_GT | SyntaxKind::LT | SyntaxKind::LT_SLASH => {
            p.current_range()
        }
        _ => return parse_refused_value(p, tag, name),
    };
    p.error_missing_value(missing_at, "=");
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
    let text = p.text_in_reach();
    while text[at..].starts_with("/*") || text[at..].starts_with("//") {
        let (end, how) = refused_comment_end(text, at);
        match how {
            CommentEnd::AtAnother => return false,
            CommentEnd::AtLineEnd if p.in_one_line_hole() => return true,
            _ => at = p.blanks_end(end),
        }
    }
    text[at..].starts_with('"') || text[at..].starts_with("@{")
}

/// `"…"`, read in `Mode::AttrText`, with its one-line `@{ }` holes. When it was left open, and so
/// broke off at its line's end, a hole that broke off with it has had the error, and the value gets
/// none of its own (Compiler → 10. The front end → The lexers → How one mode is built; Compiler →
/// 10. The front end → The parser → Recovery). A hole that closed says nothing of the value's end,
/// whatever is wrong in it. The value is `attribute`'s.
fn parse_quoted_value(p: &mut Parser<'_>, attribute: &str) -> AttrEnd {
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
                report_names_in_value(p, attribute, value, &names);
                break AttrEnd::Read;
            }
            ValuePart::CutAtLine => {
                if !hole_broke_off {
                    p.error_at(Code::S047, open_range, []);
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

/// A value written neither in double quotes nor as `@{ }`: one error node, with one error over
/// the whole value (Language specification → Markup → Attributes). One in other quotes ends at
/// its closing quote. Any other ends as a [`BareValue`], with each `{…}` in it taken whole: JSX's
/// `{() => { … }}` spans lines as a handler's code does. What brackets left open on its line hold
/// after that, up to where they close on a later one, goes into the node too, and is no attribute
/// with a mistake of its own.
///
/// `laros fix` rewrites only a value in other quotes: that's text for certain, unless it's nothing but a
/// name in braces. What the rest was meant to be, text or code, is a guess the fix line shows.
fn parse_refused_value(p: &mut Parser<'_>, tag: &str, name: &str) -> AttrEnd {
    let err = p.start();
    let rest = &p.text()[p.offset()..];
    if !(rest.starts_with("//") || rest.starts_with("/*")) {
        p.bump_trivia();
    }
    let start = p.offset();
    let mut value = Value::new(p.text(), start);
    if let Some(end) = quoted_word_end(p.text_in_reach(), start) {
        value.quoted = true;
        p.bump_text_to(SyntaxKind::ATTR_TEXT, end);
    } else {
        if let Some(end) = comment_end(p.text_in_reach(), start) {
            value.comment = true;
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
            value.whole = p.skip_jsx_braces();
            if !value.whole {
                break;
            }
            value.braces.push((braces, p.offset()));
        }
        value.spaced = bare.spaced;
        value.left_open = bare.left_open;
    }
    value.end = p.offset();
    let whole = value.whole;
    let rest_end =
        rest_in_brackets(p.text_in_reach(), start, value.end).filter(|_| whole && !value.quoted);
    value.goes_on = rest_end.is_some();

    let range = range_usize(start, value.end);
    let right = written_right(p, tag, name, &value);
    let args = [Arg::Text(right.text.into())];
    p.cover(range);
    match right.edit {
        Some(edit) if edit.is_safe => p.error_with_fix(Code::S120, range, args, edit.value),
        Some(edit) => p.error_with_unsafe_fix(Code::S120, range, args, range, edit.value),
        None => p.error_at(Code::S120, range, args),
    }
    if let Some(rest_end) = rest_end {
        p.bump_text_to(SyntaxKind::ATTR_TEXT, rest_end);
    }
    err.complete(p, SyntaxKind::ERROR);
    if whole {
        AttrEnd::Refused
    } else {
        p.note_broken_string(range);
        AttrEnd::CutAtLine
    }
}
