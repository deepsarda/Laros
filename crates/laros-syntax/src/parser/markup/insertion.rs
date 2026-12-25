//! `@{ … }` in markup, in content and as an attribute's value, and where one left open ends
//! (Language specification → Markup → Inserting values).

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S021};

use crate::SyntaxKind;
use crate::lexer::{
    Mode, starts_at_keyword, starts_hole, starts_tag, starts_tag_in_code, tag_name_len,
};
use crate::parser::{ClosingTags, HoleEnd, Nest, Parser, expr, stmt};

use super::next_attribute::{attributes_at, name_at_end};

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
/// Its code ends early at a closing tag that belongs to the markup around it, and, in a
/// one-line hole, at its line's end. Any other closing tag, before a `}` that closes the hole, is
/// that code's one mistake: in `@{a </b>}` with no `<b>` open, the hole closes as written
/// (Compiler → 10. The front end → The parser → Recovery, rule 2). A one-line hole that broke off
/// after an error inside it gets no error of its own: its missing `}` is the same slip (Compiler →
/// 10. The front end → The lexers → How one mode is built). After one [left
/// open](Parser::end_of_hole_left_open), the quoted value goes on where the hole's own value ends.
///
/// One that may span lines and is certainly left open on its first ([`CodeEnd::LeftOpen`]) ends
/// with that line too, so the markup below reads as usual, and its missing `}` is the one error.
/// Code that broke there is an error node: what it makes of the markup it swallowed on the line
/// isn't what anyone wrote. One left open where its tag certainly goes on
/// ([`CodeEnd::TagGoesOn`]) ends there, and swallows nothing.
pub(super) fn parse_insertion(p: &mut Parser<'_>, place: InsertionIn) -> HoleEnd {
    let one_line = place == InsertionIn::QuotedValue;
    let caller_mode = p.mode();
    let end = p.nested(Nest::Block, |p| {
        let m = p.start();
        let open_range = p.current_range();
        p.bump(); // `@{`
        let in_code = p.checkpoint();
        let left_open_end = if one_line {
            p.end_of_hole_left_open(p.offset(), caller_mode)
        } else {
            None
        };
        let code_end = match left_open_end {
            Some(_) => CodeEnd::LeftOpen,
            None => code_end(p, place),
        };
        let left_open = !one_line && matches!(code_end, CodeEnd::LeftOpen | CodeEnd::TagGoesOn(_));
        let ends_code = if let CodeEnd::Closed(at) = code_end {
            ClosingTags::NoneBefore(at)
        } else if left_open || place != InsertionIn::Content {
            // In a start tag, whose element isn't open yet, one is most likely that element's.
            ClosingTags::Every
        } else {
            ClosingTags::OrMisspelt
        };
        let parse_code = |p: &mut Parser<'_>| parse_insertion_code(p, place, ends_code);
        let end = if left_open {
            let code = p.start();
            let end = if let CodeEnd::TagGoesOn(at) = code_end {
                if p.hole_before(at, parse_code) == HoleEnd::Closed {
                    HoleEnd::Closed
                } else {
                    HoleEnd::TagGoesOn
                }
            } else {
                p.one_line_hole(parse_code)
            };
            // The missing `}` is the one error, unless some construct in the code read past what
            // ends it and came to a `}` after all.
            let missing = end != HoleEnd::Closed;
            if let Some(hole) = m.span(p).filter(|_| missing) {
                // A wrong sign is a mistake of its own.
                p.cover(TextRange::new(open_range.end(), hole.end()));
            }
            if p.found_mistake_since(in_code) {
                code.complete_unless_empty(p, SyntaxKind::ERROR);
            } else {
                code.abandon(p);
            }
            end
        } else if let Some(end) = left_open_end {
            p.hole_left_open(end, |p| {
                parse_code(p);
            });
            HoleEnd::Open
        } else if one_line {
            p.one_line_hole(parse_code)
        } else {
            parse_code(p)
        };
        if end == HoleEnd::Closed {
            if one_line {
                p.report_hole_over_lines(open_range, caller_mode);
            }
        } else {
            let message = S021 {
                open: p.quote(open_range),
                close: NoteId::CloseHole,
            };
            if one_line {
                p.report_cut_hole(open_range, caller_mode);
            } else if left_open {
                p.note_cut_bracket(open_range);
                p.error_at(message, open_range);
            } else {
                p.report_unclosed(message, open_range);
            }
        }
        m.complete(p, SyntaxKind::INSERTION_EXPR);
        end
    });
    p.switch_mode(caller_mode);
    // An over-deep insertion is one error node through its `}` already.
    end.unwrap_or(HoleEnd::Closed)
}

/// The code of an `@{ }` and its `}`, from after the `@{`: zero or more statements, then a final
/// value. `closing_tags` end it.
fn parse_insertion_code(
    p: &mut Parser<'_>,
    place: InsertionIn,
    closing_tags: ClosingTags,
) -> HoleEnd {
    p.switch_mode(Mode::Code);
    let ctx = p.ctx().insertion(closing_tags);
    p.with_ctx(ctx, |p| {
        let list = |p: &mut Parser<'_>| {
            stmt::parse_stmt_list(p, SyntaxKind::R_BRACE, stmt::StmtList::Insertion);
        };
        // Only an attribute's whole value can be a map.
        if place == InsertionIn::Tag {
            list(p);
        } else {
            expr::without_inner_braces(p, list);
        }
        if p.eat(SyntaxKind::R_BRACE) {
            HoleEnd::Closed
        } else if p.at_hole_end() {
            HoleEnd::CutAtLine
        } else {
            HoleEnd::Open
        }
    })
}

/// Where the code of an `@{` ends, as far as its first line tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CodeEnd {
    /// At the `}` at this byte, on the line.
    Closed(usize),
    /// The `@{` is certainly never closed.
    LeftOpen,
    /// It's certainly never closed, and its tag goes on after this byte.
    TagGoesOn(usize),
    Unsure,
}

/// Where the code at the cursor ends, after the `@{` of an insertion that stands at `place`.
fn code_end(p: &Parser<'_>, place: InsertionIn) -> CodeEnd {
    let start = p.offset();
    let (line, end) = scan_line(p, start, place);
    let at = start + line.len();
    let rest = p.rest_in_reach(at);
    if end == LineEnd::Closed && rest.starts_with('}') {
        CodeEnd::Closed(at)
    } else if end == LineEnd::TagGoesOn {
        CodeEnd::TagGoesOn(start + line.trim_end().len())
    } else if is_left_open(line, end, rest) {
        CodeEnd::LeftOpen
    } else if place == InsertionIn::Tag && end == LineEnd::InTheHole && line.trim().is_empty() {
        // All of its code stands below. There only the tag tells that it's left open.
        let start = at + rest.len() - rest.trim_start().len();
        match scan_line(p, start, place) {
            (line, LineEnd::TagGoesOn) => CodeEnd::TagGoesOn(start + line.trim_end().len()),
            _ => CodeEnd::Unsure,
        }
    } else {
        CodeEnd::Unsure
    }
}

/// Whether the `@{` whose code's first line is `line`, which comes to `end`, is certainly never
/// closed: a closing tag stands in that code, or starts the next line, or the line ends after a
/// complete value, with no bracket of its own open, and what follows, in `rest`, is the markup
/// around it: a tag, an `@` keyword, or words before one of those or the file's end rather than
/// before a `}`.
///
/// It says no to one with a `{` of its own open as well, which its code ends and reports with it.
/// And it says no where the code could still go on, so no hole that closes is ever cut: after an
/// operator, a `(` or a declaration, whose value, or the insertion's, may stand on the next line;
/// after the start of a declaration that [goes on](goes_on_as_a_declaration) there; and where it
/// can't tell, at a comment, a tag or a string of several lines inside the hole.
fn is_left_open(line: &str, end: LineEnd, rest: &str) -> bool {
    let below = rest.trim_start();
    match end {
        LineEnd::ClosingTag => return true,
        LineEnd::InTheHole | LineEnd::InABracket if below.starts_with("</") => return true,
        LineEnd::Closed | LineEnd::TagGoesOn | LineEnd::InABracket | LineEnd::Unsure => {
            return false;
        }
        LineEnd::InTheHole => {}
    }
    // The `>` is the tag's own, after a value: `<div class:on=@{ok>`.
    let code = line.trim_end();
    let value = code.strip_suffix("/>").or(code.strip_suffix('>'));
    let has_tag_end = value.is_some();
    let value = value.unwrap_or(code).trim_end();
    // No tag is the member a `.` names.
    if value.ends_with('.') {
        return starts_markup(below);
    }
    if !ends_a_value(value) || starts_more_than_a_value(value) || goes_on_as_a_declaration(below) {
        return false;
    }
    if starts_markup(below) && !compares(below) {
        return true;
    }
    // Words there, or already on its line (`Hello @{name and more`), are text: no operator joins
    // them to the value.
    let first_word = below.split(|c| !is_word_char(c)).next().unwrap_or_default();
    let words_below = !has_tag_end && !matches!(first_word, "" | "is" | "else");
    (words_below || holds_two_words(value)) && !reaches_a_close(below)
}

/// Whether the text `next`, at a line's start, starts what only markup can hold.
fn starts_markup(next: &str) -> bool {
    next.starts_with("</")
        || (next.starts_with('<') && starts_tag_in_code(next, 0))
        || starts_at_keyword(next, 0)
}

/// Whether the text `next`, at a line's start below a value, goes on with it by the `<>` of another
/// language: a blank stands after the sign, and the hole closes after its right side.
fn compares(next: &str) -> bool {
    next.strip_prefix("<>")
        .is_some_and(|right| right.starts_with([' ', '\t']) && reaches_a_close(right))
}

const fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Whether `code` ends where a value may: at a name, a literal or a closing bracket. After an
/// `await`, the value is still to come.
fn ends_a_value(code: &str) -> bool {
    let last_word = code.rsplit(|c| !is_word_char(c)).next();
    last_word != Some("await")
        && code.ends_with(|c| is_word_char(c) || matches!(c, ')' | ']' | '}' | '"'))
}

/// Whether the text `below` a hole's first line goes on with a declaration that starts on it: the
/// `=` stands there, and the name before it may too, as in `Post first` above `= posts.at(0)`.
fn goes_on_as_a_declaration(below: &str) -> bool {
    let after_words = below.trim_start_matches(|c: char| is_word_char(c) || c.is_whitespace());
    after_words.starts_with('=')
}

/// Whether `code`, the first line of a hole, may be followed by a value on the next: a constant's
/// declaration, whose insertion's value comes after it, or an `if`, whose branch may.
fn starts_more_than_a_value(code: &str) -> bool {
    let mut words = code.split(|c| !is_word_char(c));
    let assigns = code.match_indices('=').any(|(at, _)| {
        !code[..at].ends_with(['=', '!', '<', '>']) && !code[at + 1..].starts_with(['=', '>'])
    });
    assigns || words.any(|word| matches!(word, "if" | "else" | "match" | "is"))
}

/// Whether two words stand side by side in `code`, as no value has them but after `await`.
fn holds_two_words(code: &str) -> bool {
    let words: Vec<&str> = code
        .split([' ', '\t'])
        .filter(|word| !word.is_empty())
        .collect();
    words.windows(2).any(|pair| {
        let [left, right] = pair else { return false };
        left.chars().all(is_word_char) && *left != "await" && right.chars().all(is_word_char)
    })
}

/// Whether a `}` comes in `text` before the next tag or `@`, where a hole left open above it
/// may close after all. If it does, `text` is code: what stands in a string or a comment there
/// decides nothing, nor does the `<` of `List<number>`.
fn reaches_a_close(text: &str) -> bool {
    let mut at = 0;
    while let Some(next) = text[at..].find(['}', '@', '<', '"']) {
        at += next;
        let rest = &text[at..];
        at += match rest.as_bytes()[0] {
            b'}' => return true,
            b'@' => return false,
            b'"' if text[..at].ends_with('\\') => 1,
            b'"' => string_len(rest),
            _ if rest.starts_with("<!--") => match rest.find("-->") {
                Some(end) => end + "-->".len(),
                None => return false,
            },
            _ if rest.starts_with("</") => return false,
            // Straight after a word it compares, or opens type arguments. In a text it may start a
            // tag there, whose closing tag says so.
            _ if starts_tag_in_code(rest, 0) && !text[..at].ends_with(is_word_char) => {
                return false;
            }
            _ => 1,
        };
    }
    false
}

/// How long the string is that opens at the start of `text`, with its quotes. A quote that no
/// other closes, on its line or, for a `"""`, anywhere, is a character of a text.
fn string_len(text: &str) -> usize {
    const MULTILINE: &str = "\"\"\"";
    if let Some(inside) = text.strip_prefix(MULTILINE) {
        let end = inside.find(MULTILINE);
        return MULTILINE.len() + end.map_or(0, |end| end + MULTILINE.len());
    }
    let mut after_backslash = false;
    let end = text[1..].find(|c| {
        let ends = c == '\n' || (c == '"' && !after_backslash);
        after_backslash = c == '\\' && !after_backslash;
        ends
    });
    match end {
        Some(end) if text[1 + end..].starts_with('"') => end + 2,
        _ => 1,
    }
}

/// What the first line of a hole's code comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineEnd {
    /// The `}` that closes the hole, or a bracket that closes none of the line's.
    Closed,
    /// The closing tag of an element open around the hole, or, in a hole not closed on the line,
    /// any other: no code holds one.
    ClosingTag,
    /// Another attribute of the tag the hole is an attribute of, or the tag's `/>`, on the line or
    /// at the start of the next, with every bracket and string opened before it closed: no code
    /// holds one.
    TagGoesOn,
    /// The line's end, with every bracket and string opened on it closed.
    InTheHole,
    /// The line's end, inside a bracket or a string opened on it.
    InABracket,
    /// A tag, a comment or a `"""`, which this scan doesn't read, or a `{` left open, whose code
    /// may stand on the lines below.
    Unsure,
}

/// Reads the line of a hole's code from byte `start`, where the code starts, for its brackets and
/// strings: the line up to what decided, and what that was. The hole stands at `place`.
fn scan_line<'a>(p: &Parser<'a>, start: usize, place: InsertionIn) -> (&'a str, LineEnd) {
    let text = p.rest_in_reach(start);
    let bytes = text.as_bytes();
    // Where the first closing tag stands that closes no element open around the hole.
    let mut stray_tag = None;
    // Whether the hole's tag may go on here: no other tag came, and no `>` outside the code's
    // brackets. The `>` of a `=>` is a handler's.
    let mut in_tag = place == InsertionIn::Tag;
    // Where the last attributes looked at end, which aren't the tag's.
    let mut looked_to = 0;
    // What closes each bracket open, innermost last; a `"` for a string, whose `@{` opens code.
    let mut open = Vec::new();
    let mut at = 0;
    let end = loop {
        let rest = &bytes[at.min(bytes.len())..];
        let Some(&byte) = rest.first().filter(|&&byte| byte != b'\n') else {
            let below = text.len() - text[at.min(text.len())..].trim_start().len();
            break if let Some(tag) = stray_tag {
                at = tag;
                LineEnd::ClosingTag
            } else if in_tag && open.is_empty() && attributes_at(text, below).in_a_tag {
                LineEnd::TagGoesOn
            } else if open.is_empty() {
                LineEnd::InTheHole
            } else if open.contains(&b'}') {
                LineEnd::Unsure
            } else {
                LineEnd::InABracket
            };
        };
        if open.last() == Some(&b'"') {
            match byte {
                b'"' => {
                    open.pop();
                }
                b'\\' if rest.get(1) != Some(&b'\n') => at += 1,
                _ if starts_hole(rest) => {
                    open.push(b'}');
                    at += 1;
                }
                _ => {}
            }
            at += 1;
            continue;
        }
        match byte {
            b'"' if rest.starts_with(b"\"\"\"") => break LineEnd::Unsure,
            b'"' => open.push(b'"'),
            b'(' => open.push(b')'),
            b'[' => open.push(b']'),
            b'{' => open.push(b'}'),
            b')' | b']' | b'}' => {
                if open.pop() != Some(byte) {
                    break LineEnd::Closed;
                }
            }
            b'=' if in_tag && open.is_empty() && at >= looked_to => {
                if let Some(name) = name_at_end(&text[..at]) {
                    let attributes = attributes_at(text, name);
                    if attributes.in_a_tag {
                        at = name;
                        break LineEnd::TagGoesOn;
                    }
                    looked_to = attributes.end;
                }
            }
            b'/' if in_tag && open.is_empty() && rest.starts_with(b"/>") => {
                break LineEnd::TagGoesOn;
            }
            b'>' if open.is_empty() && !text[..at].ends_with('=') => in_tag = false,
            // A hole inside this one's code has an error of its own. What follows it still tells.
            b'@' if rest.starts_with(b"@{") && open.is_empty() && text[..at].ends_with('=') => {
                open.push(b'}');
                at += 1;
            }
            b'<' if rest.starts_with(b"</") && !open.contains(&b'}') => {
                let name = at + "</".len();
                let name_end = name + tag_name_len(text, name);
                if p.has_open_element(&text[name..name_end]) {
                    break LineEnd::ClosingTag;
                }
                stray_tag.get_or_insert(at);
                in_tag = false;
                at = name_end;
                continue;
            }
            // Straight after a word it compares, or opens type arguments. After an `else`, it starts
            // an element.
            b'<' if text[..at].ends_with(is_word_char) => in_tag = false,
            b'<' if rest.starts_with(b"<!--") || starts_tag(text, at) => break LineEnd::Unsure,
            b'/' if rest.starts_with(b"//") || rest.starts_with(b"/*") => break LineEnd::Unsure,
            b'\'' | b'`' | b'@' => break LineEnd::Unsure,
            _ => {}
        }
        at += 1;
    };
    (&text[..at.min(bytes.len())], end)
}
