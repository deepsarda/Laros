//! The arguments that the parser's errors print: what was expected and what was found, and code and
//! tokens in backquotes.

use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;

/// `S020`'s arguments: what was `expected`, what was `found`, and the fix. A found token
/// that belongs to nothing there (`junk`) is to be removed; anything else follows where the
/// expected thing is missing.
pub(crate) fn expected_found(expected: Arg, found: Arg, junk: bool) -> [Arg; 3] {
    let fix = if junk {
        Arg::Note(
            NoteId::RemoveOrWriteInItsPlace,
            [found.clone(), expected.clone()].into(),
        )
    } else {
        Arg::Note(NoteId::AddHere, [expected.clone()].into())
    };
    [expected, found, fix]
}

/// Whether a token of `kind` is clearly extra wherever something is expected and missing:
/// an operator that stands only between two values, so nothing the parser expects starts
/// with it. `-` and `!` start values, `<` and `>` open and close tags and type arguments,
/// and `=`, `:` and `=>` follow what's missing before them, so none of those is.
pub(crate) const fn is_junk(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::PLUS
            | SyntaxKind::STAR
            | SyntaxKind::SLASH
            | SyntaxKind::PERCENT
            | SyntaxKind::EQ_EQ
            | SyntaxKind::BANG_EQ
            | SyntaxKind::LT_EQ
            | SyntaxKind::AMP_AMP
            | SyntaxKind::PIPE_PIPE
            | SyntaxKind::QUESTION_QUESTION
            | SyntaxKind::PLUS_EQ
            | SyntaxKind::MINUS_EQ
            | SyntaxKind::STAR_EQ
            | SyntaxKind::SLASH_EQ
            | SyntaxKind::PERCENT_EQ
            | SyntaxKind::REFUSED_ASSIGN
            | SyntaxKind::REFUSED_EQ_EQ_EQ
            | SyntaxKind::REFUSED_BANG_EQ_EQ
            | SyntaxKind::REFUSED_STAR_STAR
            | SyntaxKind::REFUSED_BIT_AND
            | SyntaxKind::REFUSED_BIT_XOR
            | SyntaxKind::REFUSED_SHL
            | SyntaxKind::REFUSED_SHR
            | SyntaxKind::REFUSED_USHR
    )
}

/// Whether a token of `kind` is a word, a number or a string: where another word or a value is expected,
/// it was written for it. A bracket, a `,` or a `=` follows what's missing before it.
pub(crate) const fn is_word_or_value(kind: SyntaxKind) -> bool {
    kind.is_reserved_keyword()
        || matches!(
            kind,
            SyntaxKind::NAME
                | SyntaxKind::UNDERSCORE
                | SyntaxKind::NUMBER
                | SyntaxKind::DURATION_LIT
                | SyntaxKind::SIZE_LIT
                | SyntaxKind::PERCENT_LIT
                | SyntaxKind::STRING_OPEN
                | SyntaxKind::MULTILINE_STRING_OPEN
                | SyntaxKind::BAD_STRING
                | SyntaxKind::TAGGED_STRING_NAME
        )
}

/// A fixed note of the catalogue, with no holes of its own.
pub(crate) fn note(id: NoteId) -> Arg {
    Arg::Note(id, [].into())
}

/// A token the parser expected, written out in backquotes: `` `{` ``.
pub(crate) fn token(text: &str) -> Arg {
    quoted(Arg::Text(text.into()))
}

/// Code from the file, `quote`, in backquotes: `` `else` ``.
pub(crate) fn quoted(quote: Arg) -> Arg {
    Arg::Note(NoteId::Quoted, [quote].into())
}

/// Either of two tokens the parser expected, each in backquotes: `` `,` or `)` ``.
pub(crate) fn either(a: &str, b: &str) -> Arg {
    Arg::Note(
        NoteId::EitherQuoted,
        [Arg::Text(a.into()), Arg::Text(b.into())].into(),
    )
}
