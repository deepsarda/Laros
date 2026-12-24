//! Which characters of source text show as themselves, shared by the lexer, which names the
//! others in its errors, and by diagnostics, which names them in the text it prints.

/// A character named by its code point rather than quoted (Language specification → Lexical
/// structure → Source text: "an invisible character like a non-breaking space … An invisible
/// one is named by its code point"): a control character (C0, DEL and C1); a space other than
/// the ordinary one, which reads as one (the non-breaking space, the en and em spaces and the
/// rest of Unicode's `White_Space`, the line and paragraph separators among them); or a character
/// that prints as nothing or reorders the line around it.
///
/// The last kind is Unicode's `Default_Ignorable_Code_Point`, unassigned ones included, and the
/// three marks of an interlinear annotation. The variation selectors aren't in it: one says how the
/// character before it looks, like the U+FE0F of `❤️`.
#[must_use]
pub fn is_invisible_char(ch: char) -> bool {
    ch.is_control()
        || (ch.is_whitespace() && ch != ' ')
        || matches!(
            ch,
            // The soft hyphen, and the combining grapheme joiner.
            '\u{00AD}' | '\u{034F}'
                // The Arabic letter mark, which changes the direction of text.
                | '\u{061C}'
                // The fillers of Hangul, which are letters to Unicode.
                | '\u{115F}' | '\u{1160}' | '\u{3164}' | '\u{FFA0}'
                // Two vowels of Khmer, and the vowel separator of Mongolian.
                | '\u{17B4}' | '\u{17B5}' | '\u{180E}'
                // The zero-width characters and the marks, embeddings, overrides and isolates that
                // change the direction of text, and the invisible operators.
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                // The byte-order mark, and the marks of an interlinear annotation.
                | '\u{FEFF}'
                | '\u{FFF0}'..='\u{FFFB}'
                // The format characters of shorthand and of music.
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                // The tags, on both sides of the variation selectors.
                | '\u{E0000}'..='\u{E00FF}'
                | '\u{E01F0}'..='\u{E0FFF}'
        )
}
