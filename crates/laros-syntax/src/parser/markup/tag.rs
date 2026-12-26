//! An element's start tag, in `Mode::Tag`: its name, its attributes, and where it ends when its
//! `>` is missing (Language specification → Markup → Tags, and → Attributes).

use laros_base::TextRange;
use laros_diagnostics::{
    Diagnostic, NoteId,
    messages::{S021, S078, S121},
    words::{self, Place},
};

use crate::SyntaxKind;
use crate::lexer::{holds_hole, range_usize, starts_at_keyword, starts_tag};
use crate::parser::{Parser, note};

use super::attr::{AttrEnd, parse_tag_attribute};
use super::foreign_attr::{at_foreign_attribute, parse_foreign_attribute};

/// A start tag as [`parse_start_tag`] read it.
#[derive(Debug)]
pub(super) struct StartTag {
    /// The tag's name, or the one meant when no tag is named what's written (`CardHeader` for
    /// `Card.Header`); empty when it has none.
    pub(super) name: String,
    /// The tag's name, as written.
    pub(super) written: String,
    /// The `<` and the name after it: what a message about the element quotes and marks.
    pub(super) head: TextRange,
    pub(super) end: TagEnd,
}

/// How a start tag ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) enum TagEnd {
    /// At its `/>`, or, without its `>`, where the text or the block around it ends: the element
    /// ends there too.
    Closed,
    /// At its `>`: its content follows.
    Open,
    /// Without its `>` or, as JSX's `<>`, without a name, which is reported, or as React's fragment,
    /// which is too, where its content starts all the same. A closing tag that never comes is part of that one mistake: a tag
    /// still being typed has none. So is one after a value without quotes that holds the `/`
    /// before the `>`: `<div data=a/b/>` may well have been closed there.
    Unfinished,
}

/// `<` TAG_NAME attributes (`>` | `/>`), in `Mode::Tag`.
///
/// **A tag still being typed ends where its content or what's around it starts**
/// ([`unfinished_at`]), with one error at its `<`, and the lines below it read as usual
/// (Language specification → Markup → Attributes). What was read as attributes on the lines below
/// its first is part of that mistake: in `<sp` above `number a = 1`, they're the code that
/// follows it. One with code in it keeps its errors. An attribute's value that broke off at its
/// line swallowed the `>`, so there the tag ends with no error of its own: the value's is the
/// one, and the element is still open (Compiler → 10. The front end → The lexers → How one mode
/// is built; Compiler → 10. The front end → The parser → Recovery, rule 3).
pub(super) fn parse_start_tag(p: &mut Parser<'_>) -> StartTag {
    let start_tag = p.start();
    let open = p.current_range();
    p.bump(); // `<`
    let written = parse_start_tag_name(p, open);
    let name = one_name(&written);
    let head = start_tag.span(p).unwrap_or(open);
    // How the attribute before the cursor ended: what follows a value with an error of its own
    // may be more of that value.
    let mut before = AttrEnd::Read;
    // What was read as attributes below the tag's first line, with no code in it.
    let mut below = Vec::new();
    let mut is_below = false;
    let end = loop {
        if let Some(end) = unfinished_at(p, false) {
            if before != AttrEnd::Missing {
                report_unfinished(p, open, head);
                p.make_part_of_error(below);
            }
            take_tag_comment(p);
            break end;
        }
        is_below |= p.current_break_before();
        let part = p.checkpoint();
        match p.current() {
            SyntaxKind::GT => {
                let slash_in_value =
                    before == AttrEnd::Refused && p.text()[..p.offset()].ends_with('/');
                p.bump();
                break if written.is_empty() || is_fragment(&written) || slash_in_value {
                    TagEnd::Unfinished
                } else {
                    TagEnd::Open
                };
            }
            SyntaxKind::SLASH_GT => {
                p.bump();
                break TagEnd::Closed;
            }
            SyntaxKind::ATTR_NAME => {
                before = parse_tag_attribute(p, &name);
                if before == AttrEnd::CutAtLine {
                    break TagEnd::Unfinished;
                }
            }
            _ if at_foreign_attribute(p) => {
                before = parse_foreign_attribute(p, &name);
                if before == AttrEnd::CutAtLine {
                    break TagEnd::Unfinished;
                }
            }
            _ => {
                if !parse_junk(p, before) {
                    break TagEnd::Unfinished;
                }
            }
        }
        let read = p.span_since(part).filter(|_| is_below);
        below.extend(read.filter(|&read| !holds_hole(&p.text()[read])));
    };
    start_tag.complete(p, SyntaxKind::START_TAG);
    StartTag {
        name,
        written,
        head,
        end,
    }
}

/// Where a start tag without its `>` ends, if it ends at the cursor (Compiler → 10. The front end
/// → The parser → Recovery): at a closing tag or another tag, since no attribute holds a `<`; at
/// a line that starts with an `@` keyword, which starts the tag's content; at a `}` that closes a
/// block around the tag, which no error swallows (rule 2), unless the tag's `>` follows on its
/// line; and where the text ends. `in_braces` is whether the caller has a `{` of its own open
/// around the tag.
pub(in crate::parser) fn unfinished_at(p: &mut Parser<'_>, in_braces: bool) -> Option<TagEnd> {
    let kind = p.current();
    let at = p.current_token_start();
    match kind {
        SyntaxKind::EOF => Some(TagEnd::Closed),
        SyntaxKind::LT_SLASH => Some(TagEnd::Unfinished),
        SyntaxKind::LT if starts_tag(p.text(), at) && p.nth(1) != SyntaxKind::GT => {
            Some(TagEnd::Unfinished)
        }
        SyntaxKind::ATTR_TEXT if p.current_break_before() && starts_at_keyword(p.text(), at) => {
            Some(TagEnd::Unfinished)
        }
        SyntaxKind::ATTR_TEXT
            if p.text()[at..].starts_with('}')
                && (in_braces || p.closes_enclosing_bracket(SyntaxKind::R_BRACE))
                && (p.current_break_before() || !line_from(p.text(), at).contains('>')) =>
        {
            Some(TagEnd::Closed)
        }
        _ => None,
    }
}

/// Takes a refused `//` or `/*` at the cursor, where a tag ends without its `>`. Read as the tag's
/// comment, with its error, it's no text of what follows, and is read once.
pub(super) fn take_tag_comment(p: &mut Parser<'_>) {
    let rest = p.rest_in_reach(p.offset()).trim_start();
    if rest.starts_with("//") || rest.starts_with("/*") {
        p.bump_trivia();
    }
}

/// The text from byte `at` to its line's end.
fn line_from(text: &str, at: usize) -> &str {
    let rest = &text[at..];
    &rest[..rest.find('\n').unwrap_or(rest.len())]
}

/// `S021` at the `<` of a start tag, written `head`, whose `>` is missing.
fn report_unfinished(p: &mut Parser<'_>, open: TextRange, head: TextRange) {
    let message = S021 {
        open: p.quote(head),
        close: NoteId::CloseStartTag,
    };
    if p.at(SyntaxKind::EOF) {
        p.report_unclosed(message, open);
    } else {
        p.error_at(message, open);
    }
}

/// Text among a tag's attributes that's none of one: everything up to the next attribute, the
/// tag's end or where an unfinished one ends is one error node, with one error over it (Compiler
/// → 10. The front end → The parser → Recovery, rule 1). It has none of its own after a value
/// that's refused or missing, of which it's more (`on:click=() => save()`), and none where the
/// tag turns out to lack its `>`: what stood in the tag was its content (`<p@{name}</p>`).
/// Returns `false` when a `"` or a `{` in it broke off at its line, and the tag with it.
fn parse_junk(p: &mut Parser<'_>, before: AttrEnd) -> bool {
    let run = p.start();
    let mut cut = None;
    let mut unfinished = false;
    while !unfinished
        && !matches!(
            p.current(),
            SyntaxKind::GT | SyntaxKind::SLASH_GT | SyntaxKind::ATTR_NAME
        )
    {
        let unit = p.current_range();
        if !p.skip_tag_unit() {
            // The tag ends here, so what follows is its content, and no attribute's to look for.
            cut = Some(unit);
            break;
        }
        unfinished = unfinished_at(p, false).is_some();
        if at_foreign_attribute(p) {
            break;
        }
    }
    if let Some(span) = run.span(p) {
        if matches!(before, AttrEnd::Refused | AttrEnd::Missing) || unfinished {
            p.cover(span);
        } else {
            p.cover(span);
            if matches!(&p.text()[span], "," | ";") {
                p.error_with_unsafe_fix(S078 {}, span, span, "");
            } else {
                p.error_at(S078 {}, span);
            }
        }
    }
    if let Some(unit) = cut {
        p.note_broken_string(unit);
    }
    run.complete(p, SyntaxKind::ERROR);
    cut.is_none()
}

/// The name after a start tag's `<`, reported when it's missing, as in the `<>` that `open` starts, or no
/// name of a tag. Returns it as written.
fn parse_start_tag_name(p: &mut Parser<'_>, open: TextRange) -> String {
    if p.at(SyntaxKind::GT) {
        let range = open.cover(p.current_range());
        p.report_group(range);
        return String::new();
    }
    if !p.at(SyntaxKind::ATTR_NAME) {
        p.error_expected_here(note(NoteId::ATagName));
        return String::new();
    }
    let start = p.current_token_start();
    let name = bump_tag_name(p);
    let range = range_usize(start, start + name.len());
    if is_fragment(name) {
        let row = words::row("Fragment", Place::Element).expect("React's fragment has a row");
        let error = Diagnostic::of_word(row, name, p.anchor(range));
        p.record(error, range);
    } else if name.contains('.') {
        p.error_at(S121::Dot {}, range);
    } else if name.contains(':') {
        p.error_at(S121::Colon {}, range);
    }
    name.to_owned()
}

/// Takes the name of a start or a closing tag at the cursor as one `TAG_NAME`. One that's no
/// name of a tag, like `svg:rect` or `Card.Header`, goes in an error node: nothing is named that,
/// so nothing looks for it.
pub(super) fn bump_tag_name<'a>(p: &mut Parser<'a>) -> &'a str {
    let start = p.current_token_start();
    let name = p.tag_name_at(start);
    if is_one_name(name) {
        p.bump_remap(Some(SyntaxKind::TAG_NAME));
    } else {
        let err = p.start();
        p.bump_prefix(SyntaxKind::TAG_NAME, name.len());
        err.complete(p, SyntaxKind::ERROR);
    }
    name
}

/// Whether `name` is that of React's fragment, which groups children: `<React.Fragment>`. It's no
/// element to write another way, so its tags are the one mistake, with what they hold and lack.
fn is_fragment(name: &str) -> bool {
    name == "React.Fragment"
}

/// Whether `name` can name a tag: one name, with no `:` or `.` (Language specification → Markup →
/// Tags, `tag_name`).
fn is_one_name(name: &str) -> bool {
    !name.contains([':', '.'])
}

/// The one name that `name` was meant to be, which is `name` itself when a tag can have it: what
/// follows the namespace of `svg:rect` or a `React.`, and the parts of `Card.Header` joined, each with
/// its first letter in upper case.
pub(super) fn one_name(name: &str) -> String {
    let name = name.strip_prefix("React.").unwrap_or(name);
    let mut parts = name.split(':').rev();
    let last = parts.find(|part| !part.is_empty()).unwrap_or(name);
    let mut joined = String::new();
    for part in last.split('.') {
        let mut chars = part.chars();
        match chars.next() {
            Some(first) if last.contains('.') => joined.push(first.to_ascii_uppercase()),
            Some(first) => joined.push(first),
            None => {}
        }
        joined.push_str(chars.as_str());
    }
    joined
}
