//! The sign that inserts a value into a text, and how the sign itself is written (Language
//! specification → Markup → Modes → Back to code with @).
//!
//! **There's one way, in a string, in page text and between the quotes of an attribute.** `@{name}` inserts
//! the value, and a `\` in front of an `@`, a `{` or a `}` writes that sign itself.
//!
//! **JavaScript's `${` starts a hole too**, with an error (`S193`). So what follows is read as it was most
//! likely meant, and only the sign is wrong.

use laros_diagnostics::{Arg, Code, Diagnostic, Edit, NoteId};

use crate::lexer::Src;

/// The text that a hole stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Around {
    String,
    /// Page text, or an attribute's text between its quotes.
    Markup,
}

/// Whether a hole starts where `rest` does.
pub(crate) const fn starts_hole(rest: &[u8]) -> bool {
    matches!(rest, [b'$' | b'@', b'{', ..])
}

/// Whether `text` has a [hole](starts_hole) in it.
pub(crate) fn holds_hole(text: &str) -> bool {
    text.as_bytes().windows("@{".len()).any(starts_hole)
}

/// The error of the hole that starts at byte `at`, in the text of `around`, if its sign is JavaScript's.
pub(super) fn wrong_sign(src: Src<'_>, at: usize, around: Around) -> Option<Diagnostic> {
    let (before, sign) = src.text.split_at(at);
    if sign.starts_with('@') {
        return None;
    }
    let end = at + "${".len();
    let line = |id| Arg::Note(id, [].into());
    // JavaScript's `\${` is text, and `\@{` would be text here too. So nothing is written there. In a
    // string, a `\` straight before this is the second one of an escape.
    if around == Around::Markup && before.ends_with('\\') {
        let help = [NoteId::DollarAndBraceAsText, NoteId::InsertBehindABackslash];
        return Some(src.error(Code::S193, at, end, help.map(line)));
    }
    let help = [NoteId::InsertWithAnAtSign, NoteId::DollarAndBraceAsText];
    let error = src.error(Code::S193, at, end, help.map(line));
    // It's a guess even so: the two may be meant as text.
    Some(error.with_edit(Edit::unsafe_replace(src.at(at, end), "@{")))
}

/// How long the escape at byte `at` of markup's `text` is, if one starts there: a `\` in front of an `@`, a
/// `{` or a `}`, which writes the sign itself (Language specification → Markup → Modes → Back to code with
/// @, rule 8). In a row of `\` in front of a sign, each two write one, and one that's left over belongs to
/// the sign. So **an escape stands for its second half**: `\{` for `{`, `\\` for `\`, `\\\{` for `\{`.
///
/// With no sign behind them, they're text. A place inside such a row starts nothing, so each row is read once.
///
/// A string has escapes of other signs too, so its lexer reads them all (`lexer/string.rs`).
pub(crate) fn escape_len(text: &str, at: usize) -> Option<usize> {
    let rest = text.as_bytes().get(at..)?;
    if rest.first() != Some(&b'\\') || (at > 0 && text.as_bytes()[at - 1] == b'\\') {
        return None;
    }
    let slashes = rest.iter().take_while(|&&byte| byte == b'\\').count();
    let before_sign = matches!(rest.get(slashes), Some(b'@' | b'{' | b'}'));
    before_sign.then_some(slashes + slashes % 2)
}
