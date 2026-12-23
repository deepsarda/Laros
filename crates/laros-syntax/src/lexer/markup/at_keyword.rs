//! `@if`, `@for`, `@match`, `@catch` and the refused `@else` in markup content, and what a
//! message says of a keyword without its construct (Language specification → Markup → Modes →
//! Back to code with @, rules 2 and 3).

use laros_diagnostics::{Arg, Code, Diagnostic, NoteId, enough_to_show, nearest_name};

use crate::SyntaxKind;
use crate::lexer::{Src, line_break_at};
use crate::loop_text::{InLaros, header_in_laros};

use super::borrowed::check_borrowed;
use super::for_header::{bare_for_header, for_header};
use super::starts_tag;

/// One `@` keyword: its word, what a message calls one, its token kind, what its construct needs,
/// and the construct as the fix writes it, with `{}` where the person's own text goes and
/// `placeholder` when there's none.
struct AtKeyword {
    word: &'static str,
    called: &'static str,
    kind: SyntaxKind,
    needs: NoteId,
    construct: &'static str,
    placeholder: &'static str,
}

const AT_KEYWORDS: [AtKeyword; 4] = [
    AtKeyword {
        word: "if",
        called: "an @if",
        kind: SyntaxKind::AT_IF,
        needs: NoteId::ParensAroundCondition,
        construct: "@if ({}) {",
        placeholder: "x",
    },
    AtKeyword {
        word: "for",
        called: "a @for",
        kind: SyntaxKind::AT_FOR,
        needs: NoteId::ParensAroundHeader,
        construct: "@for ({}) {",
        placeholder: "T x of xs; key x.id",
    },
    AtKeyword {
        word: "match",
        called: "a @match",
        kind: SyntaxKind::AT_MATCH,
        needs: NoteId::ParensAroundValue,
        construct: "@match ({}) {",
        placeholder: "x",
    },
    AtKeyword {
        word: "catch",
        called: "a @catch",
        kind: SyntaxKind::AT_CATCH,
        needs: NoteId::ParensAroundParameters,
        construct: "@catch ({}) {",
        placeholder: "err, ctx",
    },
];

/// Tests whether the `@` at `offset` starts more than text: `@if`, `@for`, `@match` or
/// `@catch`, or an `@else`.
///
/// Returns `Some((kind, token_len, optional_typo_error))` or `None` if it is plain text. For an
/// `@else` the token is its `@` alone: in markup it's always an error, and code reads the rest
/// of it, as it reads the `@else` right after an `@if`'s block.
///
/// A keyword followed by white space and something that isn't its construct is a typo, not plain
/// text (rule 3 of Back to code with @). With a `{` further on its line, it lacks only the
/// parentheses (`@if x {`), and is read as the keyword. Without one it's most likely a word of a
/// sentence (`use @if when needed`): the text goes on after its error, and the fix, which quotes
/// no word of the sentence as a condition, still says how to write either.
///
/// A word of [another template language](check_borrowed), and a keyword [spelled
/// wrong](check_misspelled), are read as the one that's meant, where they're words of their own.
pub(super) fn check_at_keyword(
    src: Src<'_>,
    offset: usize,
) -> Option<(SyntaxKind, usize, Option<Diagnostic>)> {
    let rest = &src.text[offset + 1..];
    let after_else = rest.strip_prefix("else");
    if let Some(after) = after_else.filter(|after| ends_at_keyword(after)) {
        let meant = after.starts_with('{') || starts_something_after_blanks(after);
        return meant.then_some((SyntaxKind::AT, 1, None));
    }

    let whole_word = |kw: &&AtKeyword| rest.strip_prefix(kw.word).is_some_and(ends_at_keyword);
    let Some(kw) = AT_KEYWORDS.iter().find(whole_word) else {
        // `me@foreach` is one word.
        let before = src.text[..offset].chars().next_back();
        if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            return None;
        }
        return check_borrowed(src, offset).or_else(|| check_misspelled(src, offset));
    };
    let after = &rest[kw.word.len()..];
    let token_len = 1 + kw.word.len();
    if after_blanks(after).starts_with('(') {
        return Some((kw.kind, token_len, None));
    }
    starts_something_after_blanks(after).then(|| {
        let header = match kw.word {
            "for" => bare_for_header(after),
            _ => bare_header(after),
        };
        let kind = if header.has_block {
            kw.kind
        } else {
            SyntaxKind::MARKUP_TEXT
        };
        let own = match kw.word {
            _ if !header.has_block => InLaros::default(),
            "catch" => catch_names(header.own).into(),
            "for" => for_header(header.own).into(),
            keyword => test_or(keyword, header.own, ""),
        };
        let written_out = if own.code.is_empty() {
            kw.placeholder
        } else {
            &own.code
        };
        let fix = kw.construct.replace("{}", written_out);
        let written = || src.quote(offset, offset + token_len);
        let args = [
            src.quote(offset, offset + token_len + header.quoted_len),
            Arg::Text(kw.called.into()),
            Arg::Note(kw.needs, [].into()),
            own.quoted(&fix),
            written(),
            Arg::Text(format!("@@{}", kw.word).into()),
        ];
        let typo = src.error(Code::S025, offset, offset + token_len, args);
        (kind, token_len, Some(typo))
    })
}

/// [`check_at_keyword`] for a keyword that's spelled wrong, like the `@iff` in `@iff (a) { … }`: it has
/// one error, which names the one that's meant, and is read as that. Any word may follow an `@` in
/// text, so it's a keyword only with parentheses and a `{` after it on its line.
fn check_misspelled(
    src: Src<'_>,
    offset: usize,
) -> Option<(SyntaxKind, usize, Option<Diagnostic>)> {
    /// The longest word that's still near a keyword, in bytes.
    const LONGEST_WORD: usize = 8;
    let rest = &src.text[offset + 1..];
    let letters = rest.bytes().take_while(u8::is_ascii_alphabetic);
    let len = letters.take(LONGEST_WORD + 1).count();
    let (word, after) = rest.split_at(len);
    if !(2..=LONGEST_WORD).contains(&len)
        || !ends_at_keyword(after)
        || header_before_block(after).is_none()
    {
        return None;
    }
    let only_its_case = |kw: &&AtKeyword| kw.word.eq_ignore_ascii_case(word);
    let kw = AT_KEYWORDS.iter().find(only_its_case).or_else(|| {
        let meant = nearest_name(word, AT_KEYWORDS.iter().map(|kw| kw.word))?;
        AT_KEYWORDS.iter().find(|kw| kw.word == meant)
    })?;
    let end = offset + 1 + len;
    let meant = Arg::Text(format!("@{}", kw.word).into());
    let args = [
        src.quote(offset, end),
        Arg::Note(NoteId::DidYouMeanTheKeyword, [meant].into()),
    ];
    let error = src.error(Code::S159, offset, end, args);
    Some((kw.kind, 1 + len, Some(error)))
}

/// What the parentheses at the start of `after`, the text after a word, hold, when they and a `{`
/// after them stand on its line.
pub(super) fn header_before_block(after: &str) -> Option<&str> {
    /// How far a header is read for its `)`, in bytes: a line can hold many of these.
    const LONGEST_HEADER: usize = 256;
    let blanks = [' ', '\t'];
    let header = after.trim_start_matches(blanks);
    let mut open = 0usize;
    for (at, byte) in header.bytes().enumerate().take(LONGEST_HEADER) {
        match byte {
            b'(' => open += 1,
            b'\n' => return None,
            _ if open == 0 => return None,
            b')' if open == 1 => {
                let has_block = header[at + 1..].trim_start_matches(blanks).starts_with('{');
                return has_block.then(|| header[1..at].trim());
            }
            b')' => open -= 1,
            _ => {}
        }
    }
    None
}

/// The two names a fix writes for a `@catch`, from what's `written` where its parentheses go. One
/// name is the failure's, and the context's is added. What holds anything but names, like a type,
/// gives none.
fn catch_names(written: &str) -> String {
    let parts = written.split(',').map(str::trim);
    let names: Vec<_> = parts.filter(|part| !part.is_empty()).collect();
    if !names.iter().all(|name| is_name(name)) {
        return String::new();
    }
    match names.as_slice() {
        [] => String::new(),
        [failure] => format!("{failure}, ctx"),
        [failure, context, ..] => format!("{failure}, {context}"),
    }
}

/// Whether `text` is one name and nothing else.
pub(super) fn is_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Whether the `@` at `offset`, at the start of a line in a tag, starts an `@` keyword of the
/// markup the tag was meant to end above: the whole word, before white space, a `(` or a `{`.
/// `@click` or `@match="x"` is an attribute as another language writes it.
pub(crate) fn starts_at_keyword(text: &str, offset: usize) -> bool {
    let Some(rest) = text[offset..].strip_prefix('@') else {
        return false;
    };
    let words = AT_KEYWORDS.iter().map(|kw| kw.word).chain(["else"]);
    words
        .filter_map(|word| rest.strip_prefix(word))
        .any(|after| {
            after.is_empty()
                || after.starts_with(['(', '{'])
                || after_blanks(after).len() < after.len()
        })
}

/// Whether an `@` keyword directly followed by `after` is the whole word. A name character, a
/// `.` or a `-` there makes it part of a longer word, which is text: `@format`, `@elsewhere`,
/// `bob@match.com`.
pub(crate) fn ends_at_keyword(after: &str) -> bool {
    !after.starts_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
}

/// `after`, the text after a keyword, from where the spaces and line breaks that may stand between
/// it and its construct end. A `\r` with no `\n` after it is neither.
fn after_blanks(after: &str) -> &str {
    let bytes = after.as_bytes();
    let mut at = 0;
    while matches!(bytes.get(at), Some(b' ' | b'\t' | b'\n')) || bytes[at..].starts_with(b"\r\n") {
        at += 1;
    }
    &after[at..]
}

/// Whether `after` starts with white space, a line break included, then anything more.
fn starts_something_after_blanks(after: &str) -> bool {
    let more = after_blanks(after);
    more.len() < after.len() && !more.is_empty()
}

/// What stands where a keyword's parentheses go.
pub(crate) struct BareHeader<'a> {
    /// How much of the text after the keyword the message quotes: its spaces, then up to the
    /// first `{` on the line, or the text before a tag, an `@` or the line's end.
    pub(crate) quoted_len: usize,
    /// The person's own text, which the fix writes in parentheses: without the `)` of a pair
    /// whose `(` is what's missing, and without the `then` of another language after it, which has
    /// an error of its own.
    pub(crate) own: &'a str,
    /// Whether a `{` ends it.
    pub(crate) has_block: bool,
}

/// The header without parentheses in `after`, the text after its keyword: in `@if x {` the
/// message quotes ` x {`, and the fix writes `@if (x) {`.
pub(crate) fn bare_header(after: &str) -> BareHeader<'_> {
    let header = after.trim_start_matches([' ', '\t']);
    let spaces = after.len() - header.len();
    // One pass, which stops at whichever comes first: a file can hold many of these. No
    // condition holds an `@`, so another keyword ends it too.
    let bytes = header.as_bytes();
    let mut tag_at = None;
    let end = (0..bytes.len())
        .find(|&i| match bytes[i] {
            b'{' | b'@' => true,
            b'<' if bytes.get(i + 1) == Some(&b'/') => true,
            b'<' => {
                // `@if a <b {` compares, and `@if <b>x</b>` is a word before a tag: only a `{`
                // further on tells.
                tag_at = tag_at.or_else(|| starts_tag(header, i).then_some(i));
                false
            }
            _ => line_break_at(bytes, i),
        })
        .unwrap_or(bytes.len());
    let has_block = bytes.get(end) == Some(&b'{');
    let end = if has_block {
        end
    } else {
        tag_at.unwrap_or(end)
    };
    let own = header[..end].trim_end();
    let quoted_len = if has_block {
        spaces + end + 1
    } else if own.is_empty() {
        0
    } else {
        spaces + own.len()
    };
    BareHeader {
        quoted_len,
        own: without_extra_closes(without_then(own)),
        has_block,
    }
}

/// `header` without the `then` that ends it, as in `a then`. Alone, a `then` is a name.
fn without_then(header: &str) -> &str {
    header
        .strip_suffix("then")
        .filter(|before| before.ends_with([' ', '\t', ')']))
        .map_or(header, str::trim_end)
}

/// `text` without the `)`s at its end that close no `(` of its own.
fn without_extra_closes(text: &str) -> &str {
    let extra = text.matches(')').count();
    let mut extra = extra.saturating_sub(text.matches('(').count());
    let mut kept = text;
    while extra > 0
        && let Some(before) = kept.strip_suffix(')')
    {
        kept = before.trim_end();
        extra -= 1;
    }
    kept
}

/// [`own_or`] for the person's own test in the header of `keyword`, as Laros writes it. `…` for one
/// that Laros may write some other way.
pub(crate) fn test_or(keyword: &str, own: &str, placeholder: &str) -> InLaros {
    let mut test = header_in_laros(keyword, own).unwrap_or_else(InLaros::unknown);
    test.code = own_or(&test.code, placeholder).to_owned();
    test
}

/// The person's own text as a fix line writes it, or `placeholder` when there's none.
pub(crate) fn own_or<'a>(own: &'a str, placeholder: &'a str) -> &'a str {
    if own.is_empty() {
        placeholder
    } else {
        enough_to_show(own)
    }
}
