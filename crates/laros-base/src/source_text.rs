//! Reading a file's bytes as source text (Language specification → Lexical structure → Source
//! text; Compiler → The front end → Errors the lexer finds).
//!
//! A file that isn't valid UTF-8 never reaches the lexer as it is: each broken byte sequence is
//! read as one U+FFFD, the replacement character, and the file has one error, naming the first
//! bad byte and its line. The rest of the file reads as usual, so one bad byte costs one error.

/// The first byte of a file that isn't part of any UTF-8 character, and the line it's on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BadUtf8 {
    /// The byte, as the file has it.
    pub byte: u8,
    /// Its line, counted from 1 by the `\n`s before it.
    pub line: u32,
}

/// A file's bytes read as text, with the first bad byte when it isn't valid UTF-8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceText {
    /// The text, each broken byte sequence read as one U+FFFD.
    pub text: String,
    /// The first bad byte, when there's one.
    pub bad_utf8: Option<BadUtf8>,
}

/// Reads `bytes` as source text. Each broken byte sequence becomes one U+FFFD by the WHATWG
/// decoder's rule, the one browsers and editors read with: the longest start of a character
/// that can't be finished is one U+FFFD (`String::from_utf8_lossy` keeps the same rule, the
/// Unicode standard's "maximal subpart").
#[must_use]
pub fn decode_source(bytes: &[u8]) -> SourceText {
    match std::str::from_utf8(bytes) {
        Ok(text) => SourceText {
            text: text.to_owned(),
            bad_utf8: None,
        },
        Err(error) => {
            let valid = &bytes[..error.valid_up_to()];
            let newlines = valid.iter().filter(|&&byte| byte == b'\n').count();
            SourceText {
                text: String::from_utf8_lossy(bytes).into_owned(),
                bad_utf8: Some(BadUtf8 {
                    byte: bytes[error.valid_up_to()],
                    line: u32::try_from(newlines).map_or(u32::MAX, |count| count.saturating_add(1)),
                }),
            }
        }
    }
}
