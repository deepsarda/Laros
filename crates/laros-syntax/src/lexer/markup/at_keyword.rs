//! `@if`, `@for`, `@match`, `@catch` and the refused `@else` in markup content, and what a
//! message says of a keyword without its construct (Language specification → Markup → Modes →
//! Back to code with @, rules 2 and 3).

use std::ops::Range;

use laros_diagnostics::{
    Arg, Diagnostic, Message, NoteId,
    messages::{S025, S159},
    nearest_name,
};
use smallvec::{SmallVec, smallvec};

use crate::SyntaxKind;
use crate::lexer::{Src, blanks_end, line_break_at};

use super::borrowed::borrowed_word;
use super::starts_tag;

/// One `@` keyword: its word, what a message calls one, its token kind, what its construct needs,
/// and what a fix writes in its parentheses where the person wrote nothing.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AtKeyword {
    word: &'static str,
    called: &'static str,
    kind: SyntaxKind,
    needs: NoteId,
    pub(crate) placeholder: &'static str,
}

impl AtKeyword {
    /// The one that `written`, with its `@`, is.
    pub(crate) fn of(written: &str) -> Option<Self> {
        let word = written.strip_prefix('@')?;
        AT_KEYWORDS.into_iter().find(|kw| kw.word == word)
    }

    /// What the error of one that lacks its parentheses says, which is `written` so: it quotes its `line`,
    /// and `fix` says what to write.
    pub(crate) fn without_parens(&self, line: Arg, fix: Arg, written: Arg) -> Message {
        let escaped = format!(r"\@{}", self.word);
        S025 {
            found: line,
            word: self.called,
            missing: self.needs,
            fix,
            text: written,
            escaped,
        }
        .into()
    }
}

const AT_KEYWORDS: [AtKeyword; 4] = [
    AtKeyword {
        word: "if",
        called: "an @if",
        kind: SyntaxKind::AT_IF,
        needs: NoteId::ParensAroundCondition,
        placeholder: "x",
    },
    AtKeyword {
        word: "for",
        called: "a @for",
        kind: SyntaxKind::AT_FOR,
        needs: NoteId::ParensAroundHeader,
        placeholder: "T x of xs; key x.id",
    },
    AtKeyword {
        word: "match",
        called: "a @match",
        kind: SyntaxKind::AT_MATCH,
        needs: NoteId::ParensAroundValue,
        placeholder: "x",
    },
    AtKeyword {
        word: "catch",
        called: "a @catch",
        kind: SyntaxKind::AT_CATCH,
        needs: NoteId::ParensAroundParameters,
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
/// Spaces, line breaks and comments may stand between a keyword and its construct. A keyword
/// followed by white space and something that isn't its construct is a typo, not plain
/// text (rule 3 of Back to code with @). With a `{` further on its line, it lacks only the
/// parentheses (`@if x {`), and is read as the keyword: the parser, which reads what stands there as
/// code, reports it. Without one it's most likely a word of a sentence (`use @if when needed`): the
/// text goes on after its error, and the fix, which quotes no word of the sentence as a condition,
/// still says how to write either.
///
/// A word of [another template language](borrowed_word), which the parser reports too, and a keyword
/// [spelled wrong](check_misspelled) are read as the one that's meant, where they're words of their
/// own.
pub(super) fn check_at_keyword(
    src: Src<'_>,
    offset: usize,
) -> Option<(SyntaxKind, usize, Option<Diagnostic>)> {
    let rest = &src.text[offset + 1..];
    let after_else = rest.strip_prefix("else");
    if let Some(after) = after_else.filter(|after| ends_at_keyword(after)) {
        let construct = &src.text[blanks_end(src, offset + "@else".len())..];
        let meant = construct.starts_with('{') || is_spaced_from(after, construct);
        return meant.then_some((SyntaxKind::AT, 1, None));
    }

    let whole_word = |kw: &&AtKeyword| rest.strip_prefix(kw.word).is_some_and(ends_at_keyword);
    let Some(kw) = AT_KEYWORDS.iter().find(whole_word) else {
        // `me@foreach` is one word.
        let before = src.text[..offset].chars().next_back();
        if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            return None;
        }
        return match borrowed_word(rest) {
            Some((word, kind)) => Some((kind, 1 + word.len(), None)),
            None => check_misspelled(src, offset),
        };
    };
    let after = &rest[kw.word.len()..];
    let token_len = 1 + kw.word.len();
    let construct = &src.text[blanks_end(src, offset + token_len)..];
    if construct.starts_with('(') {
        return Some((kw.kind, token_len, None));
    }
    if !is_spaced_from(after, construct) {
        return None;
    }
    let end = offset + token_len;
    let header = bare_header(src.text, end..src.text.len() - construct.len());
    if header.has_block {
        return Some((kw.kind, token_len, None));
    }
    let line = src.quote(offset, end + header.quoted_len);
    let fix = Arg::Text(format!("@{} ({}) {{", kw.word, kw.placeholder).into());
    let advice = Arg::Note(NoteId::WriteIt, [fix].into());
    let message = kw.without_parens(line, advice, src.quote(offset, end));
    let error = src.error(message, offset, end);
    Some((SyntaxKind::MARKUP_TEXT, token_len, Some(error)))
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
    if !(2..=LONGEST_WORD).contains(&len) || !ends_at_keyword(after) || !has_header_and_block(after)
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
    let message = S159 {
        word: src.quote(offset, end),
        fix: NoteId::DidYouMeanTheKeyword.with([meant]),
    };
    let error = src.error(message, offset, end);
    Some((kw.kind, 1 + len, Some(error)))
}

/// How far into the text after a keyword a string is one, in bytes. Each keyword on a line reads the
/// line for its `{`, so what each looks at is bounded.
const LONGEST_HEADER: usize = 256;

/// Whether `after`, the text after a word, starts with parentheses, with a `{` after them on its line.
pub(super) fn has_header_and_block(after: &str) -> bool {
    let blanks = [' ', '\t'];
    let header = after.trim_start_matches(blanks);
    let bytes = header.as_bytes();
    let mut open = 0_usize;
    let mut at = 0;
    while at < bytes.len().min(LONGEST_HEADER) {
        match bytes[at] {
            b'\n' => return false,
            b'(' => open += 1,
            _ if open == 0 => return false,
            b')' if open == 1 => {
                return header[at + 1..].trim_start_matches(blanks).starts_with('{');
            }
            b')' => open -= 1,
            _ => {
                if let Some(end) = string_end(bytes, at) {
                    at = end;
                    continue;
                }
            }
        }
        at += 1;
    }
    false
}

/// Where the string that starts at byte `start` ends, when one does there and closes on its line:
/// `"…"`, with whatever its holes hold, or `'…'` as other languages write it. A `'` after a letter is
/// the one in `don't`.
fn string_end(line: &[u8], start: usize) -> Option<usize> {
    let quote = line[start];
    let after_letter = start > 0 && line[start - 1].is_ascii_alphanumeric();
    if quote != b'"' && (quote != b'\'' || after_letter) {
        return None;
    }
    // What closes each string, and each brace in a hole, that's open.
    let mut closes: SmallVec<[u8; 8]> = smallvec![quote];
    let mut at = start + 1;
    while let Some(&byte) = line[..line.len().min(start + LONGEST_HEADER)].get(at) {
        let close = *closes.last()?;
        let in_text = close != b'}';
        at += 1;
        match byte {
            b'\n' => return None,
            _ if byte == close => {
                closes.pop();
                if closes.is_empty() {
                    return Some(at);
                }
            }
            b'\\' if in_text => at += 1,
            b'$' | b'@' if close == b'"' && line.get(at) == Some(&b'{') => {
                closes.push(b'}');
                at += 1;
            }
            b'"' if !in_text => closes.push(b'"'),
            b'{' if !in_text => closes.push(b'}'),
            _ => {}
        }
    }
    None
}

/// Whether the `@` at `offset`, at the start of a line in a tag, starts an `@` keyword of the
/// markup the tag was meant to end above: the whole word, before white space, a comment, a `(` or a
/// `{`.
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
                || after.starts_with(['(', '{', ' ', '\t'])
                || after.starts_with("<!--")
                || line_break_at(after.as_bytes(), 0)
        })
}

/// Whether an `@` keyword directly followed by `after` is the whole word. A name character, a
/// `.` or a `-` there makes it part of a longer word, which is text: `@format`, `@elsewhere`,
/// `bob@match.com`.
pub(crate) fn ends_at_keyword(after: &str) -> bool {
    !after.starts_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
}

/// Whether white space stands between a keyword and `more`, which there's some of: what's left of
/// `after`, the text after the keyword, past the spaces, line breaks and comments it starts with. A
/// comment alone is none: markup leaves nothing in its place, so `@if<!-- a -->x` shows `@ifx`.
fn is_spaced_from(after: &str, more: &str) -> bool {
    let blanks = &after[..after.len() - more.len()];
    let is_space = |c: char| c.is_ascii_whitespace();
    !more.is_empty() && (blanks.starts_with(is_space) || blanks.ends_with(is_space))
}

/// What stands where a keyword's parentheses go.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BareHeader {
    /// How much of the text after the keyword the message quotes: its blanks, then up to the
    /// first `{` on the line, or the text before a tag, an `@` or the line's end.
    pub(crate) quoted_len: usize,
    /// Whether a `{` ends it.
    pub(crate) has_block: bool,
}

/// The header without parentheses in `text` after a keyword and the `blanks` that follow it: in
/// `@if x {` the message quotes ` x {`. It stands on the keyword's line.
pub(crate) fn bare_header(text: &str, blanks: Range<usize>) -> BareHeader {
    if text[blanks.clone()].contains('\n') {
        return BareHeader {
            quoted_len: 0,
            has_block: false,
        };
    }
    let header = &text[blanks.end..];
    // One pass, which stops at whichever comes first: a file can hold many of these. No
    // condition holds an `@` outside a string, so another keyword ends it too.
    let bytes = header.as_bytes();
    let mut tag_at = None;
    let mut end = 0;
    while end < bytes.len() && !line_break_at(bytes, end) {
        match bytes[end] {
            b'{' | b'@' => break,
            b'<' if bytes.get(end + 1) == Some(&b'/') => break,
            b'<' => {
                // `@if a <b {` compares, and `@if <b>x</b>` is a word before a tag: only a `{`
                // further on tells.
                tag_at = tag_at.or_else(|| starts_tag(header, end).then_some(end));
            }
            _ if end < LONGEST_HEADER => {
                if let Some(past) = string_end(bytes, end) {
                    end = past;
                    continue;
                }
            }
            _ => {}
        }
        end += 1;
    }
    if bytes.get(end) == Some(&b'{') {
        return BareHeader {
            quoted_len: blanks.len() + end + 1,
            has_block: true,
        };
    }
    let own = header[..tag_at.unwrap_or(end)].trim_end();
    let quoted_len = if own.is_empty() {
        0
    } else {
        blanks.len() + own.len()
    };
    BareHeader {
        quoted_len,
        has_block: false,
    }
}
