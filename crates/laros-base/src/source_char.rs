//! Which characters of source text show as themselves, shared by the lexer, which names the
//! others in its errors, and by diagnostics, which names them in the text it prints.

/// A character named by its code point rather than quoted (Language specification → Lexical
/// structure → Source text: "an invisible character like a non-breaking space … An invisible
/// one is named by its code point"): a control character (C0, DEL and C1); a space other than
/// the ordinary one, which reads as one (the non-breaking space, the en and em spaces and the
/// rest of Unicode's `White_Space`, the line and paragraph separators among them); or a format
/// character that prints as nothing or reorders the line around it: the soft hyphen, the
/// zero-width characters and marks, the bidirectional embeddings, overrides and isolates, the
/// invisible operators, and the byte-order mark.
#[must_use]
pub fn is_invisible_char(ch: char) -> bool {
    ch.is_control()
        || (ch.is_whitespace() && ch != ' ')
        || matches!(
            ch,
            '\u{00AD}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{FEFF}'
        )
}
