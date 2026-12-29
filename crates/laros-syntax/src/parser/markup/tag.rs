//! An element's start tag, in `Mode::Tag`: its name, its attributes, and where it ends when its
//! `>` is missing (Language specification → Markup → Tags, and → Attributes).

use laros_base::TextRange;
use laros_diagnostics::{
    NoteId,
    messages::{S021, S078, S121},
    words::Place,
};

use crate::SyntaxKind;
use crate::lexer::{range_usize, starts_at_keyword, starts_tag};
use crate::parser::{Missing, Parser};

use super::attr::{AttrEnd, parse_tag_attribute};
use super::foreign_attr::{at_foreign_attribute, parse_foreign_attribute};
use super::next_attribute::attributes_at;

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
    /// still being typed has none.
    Unfinished,
}

/// `<` TAG_NAME attributes (`>` | `/>`), in `Mode::Tag`.
///
/// **A tag still being typed ends where its content or what's around it starts**
/// ([`unfinished_at`]), with one error at its `<`, and the lines below it read as usual
/// (Language specification → Markup → Attributes). Where an attribute's value broke off at its
/// line, the tag goes on if [its end or its next attribute follows](tag_goes_on). If not, the
/// value swallowed the `>`, so the tag ends there with no error of its own: the value's is the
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
    let end = loop {
        if let Some(end) = unfinished_at(p, false) {
            if before != AttrEnd::Missing {
                report_unfinished(p, open);
            }
            take_tag_comment(p);
            break end;
        }
        match p.current() {
            SyntaxKind::GT => {
                p.bump();
                break if written.is_empty() || is_fragment(&written) {
                    TagEnd::Unfinished
                } else {
                    TagEnd::Open
                };
            }
            SyntaxKind::SLASH_GT => {
                p.bump();
                break TagEnd::Closed;
            }
            SyntaxKind::ATTR_NAME => before = parse_tag_attribute(p, &name),
            _ if at_foreign_attribute(p) => before = parse_foreign_attribute(p),
            _ => before = parse_junk(p, before),
        }
        if before == AttrEnd::CutAtLine {
            if !tag_goes_on(p, p.offset()) {
                break TagEnd::Unfinished;
            }
            before = AttrEnd::Refused;
        }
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
/// block around the tag, which no error swallows (rule 2), unless [the tag goes on](tag_goes_on)
/// behind it; and where the text ends. `in_braces` is whether the caller has a `{` of its own open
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
                && !tag_goes_on(p, at + 1) =>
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

/// Whether the tag goes on behind byte `at`, where something in it broke off or doesn't fit: its end follows, or
/// attributes that are certainly a tag's, with a `"` left over in front or none. Behind a `}` that may close
/// another tag's value, they're that tag's, unless a `>` follows on the line: `icon=@{<Icon name="star" }`.
fn tag_goes_on(p: &Parser<'_>, at: usize) -> bool {
    let rest = p.rest_in_reach(at);
    if p.text()[..at].ends_with('}') && p.in_attribute_value() {
        return rest.lines().next().is_some_and(|line| line.contains('>'));
    }
    let next = rest.trim_start_matches(|sign: char| sign == '"' || sign.is_whitespace());
    let start = p.text_end() - next.len();
    next.starts_with('>') || attributes_at(p.text_in_reach(), start, false).in_a_tag
}

/// `S021` at the `<` of a start tag whose `>` is missing.
fn report_unfinished(p: &mut Parser<'_>, open: TextRange) {
    let message = S021::Tag {};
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
/// Returns [`AttrEnd::CutAtLine`] when a `"` or a `{` in it broke off at its line, and else what was `before` it.
fn parse_junk(p: &mut Parser<'_>, before: AttrEnd) -> AttrEnd {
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
            // It broke off at its line. Whether the tag goes on below is for the caller to decide.
            cut = Some(unit);
            break;
        }
        unfinished = unfinished_at(p, false).is_some();
        if at_foreign_attribute(p) {
            break;
        }
    }
    if let Some(span) = run.span(p) {
        p.cover(span);
        if !(matches!(before, AttrEnd::Refused | AttrEnd::Missing) || unfinished) {
            if matches!(&p.text()[span], "," | ";") {
                p.error_with_unsafe_fix(S078 {}, span, span, "");
            } else {
                p.error_at(S078 {}, span);
            }
        }
    }
    run.complete(p, SyntaxKind::ERROR);
    let Some(unit) = cut else {
        return before;
    };
    p.note_broken_string(unit);
    AttrEnd::CutAtLine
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
        p.error_expected_here(Missing::After(NoteId::MissingName));
        return String::new();
    }
    let start = p.current_token_start();
    let name = bump_tag_name(p);
    let range = range_usize(start, start + name.len());
    if is_fragment(name) {
        p.error_of_word(name, Place::Element, range);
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
