//! An attribute of a start tag: `name="text"`, `name=@{expr}`, a bare `name`, and a value written
//! any other way, which is refused as one (Language specification → Markup → Attributes).

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::{Mode, quoted_word_end, range_usize};
use crate::parser::{HoleEnd, Parser};

use super::attr_fix::{Value, written_right};
use super::bare_value::{BareValue, at_root_path, block_comment_end, rest_in_brackets};
use super::insertion::{InsertionIn, parse_insertion};
use super::quoted_value::{QuotedValue, ValuePart};

/// How an attribute ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AttrEnd {
    /// Read whole, as one Laros has.
    Read,
    /// With a value that's no Laros value, reported (`S120`).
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
    let rest = &p.text()[p.offset()..];
    if rest.starts_with("//")
        || (rest.starts_with("/*")
            && !matches!(p.current(), SyntaxKind::STRING_OPEN | SyntaxKind::AT_BRACE))
    {
        return parse_refused_value(p, tag, name);
    }
    let missing_at = match p.current() {
        SyntaxKind::STRING_OPEN => return parse_quoted_value(p),
        SyntaxKind::AT_BRACE => {
            let val = p.start();
            let hole = parse_insertion(p, InsertionIn::Tag);
            p.switch_mode(Mode::Tag);
            val.complete(p, SyntaxKind::ATTR_VALUE_HOLE);
            return if hole == HoleEnd::Closed {
                AttrEnd::Read
            } else {
                AttrEnd::CutAtLine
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

/// `"…"`, read in `Mode::AttrText`, with its one-line `@{ }` holes. When it was left open, and so
/// broke off at its line's end, a hole that broke off with it has had the error, and the value gets
/// none of its own (Compiler → 10. The front end → The lexers → How one mode is built; Compiler →
/// 10. The front end → The parser → Recovery). A hole that closed says nothing of the value's end,
/// whatever is wrong in it.
fn parse_quoted_value(p: &mut Parser<'_>) -> AttrEnd {
    let val = p.start();
    let open_range = p.current_range();
    let mut value = QuotedValue::opened_at(p, open_range.start().into());
    let mut hole_broke_off = false;
    p.bump(); // `"`
    p.switch_mode(Mode::AttrText);
    let end = loop {
        match value.part(p) {
            ValuePart::Text(end) => p.bump_text_to(SyntaxKind::ATTR_TEXT, end),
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
/// `laros fix` rewrites only a value in other quotes: that's text for certain. What the rest was
/// meant to be, text or code, is a guess the fix line shows.
fn parse_refused_value(p: &mut Parser<'_>, tag: &str, name: &str) -> AttrEnd {
    let err = p.start();
    let rest = &p.text()[p.offset()..];
    if !(rest.starts_with("//") || rest.starts_with("/*")) {
        p.bump_trivia();
    }
    let start = p.offset();
    let mut value = Value::new(p.text(), start);
    if let Some(end) = quoted_word_end(p.text(), start) {
        value.quoted = true;
        p.bump_text_to(SyntaxKind::ATTR_TEXT, end);
    } else {
        if let Some(end) = block_comment_end(p.text(), start) {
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
    // The code of a one-line hole has no later line.
    let limit = p.in_one_line_hole().then(|| p.end_of_line());
    let rest_end = rest_in_brackets(p.text(), start, value.end)
        .filter(|&end| whole && !value.quoted && limit.is_none_or(|limit| end <= limit));
    value.goes_on = rest_end.is_some();

    let range = range_usize(start, value.end);
    let right = written_right(p, tag, name, &value);
    let args = [Arg::Text(right.text.into())];
    p.cover(range);
    match right.value_if_certain {
        Some(replacement) => p.error_with_fix(Code::S120, range, args, replacement),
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
