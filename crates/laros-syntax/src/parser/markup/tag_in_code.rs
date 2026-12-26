//! Closing tags met in code, which no code can hold: one that closes nothing, wherever it stands
//! among statements or in brackets (Language specification → Markup → Tags, rule 5).

use crate::lexer::Mode;
use crate::parser::Parser;

use super::closing::parse_stray_closing_tag;

/// A closing tag in code that closes nothing, read as one in content is. Where the code before it
/// broke off at it, that's its one error.
pub(crate) fn parse_closing_tag_in_code(p: &mut Parser<'_>) {
    let said = p.said_at_cursor();
    parse_closing_tag_from_code(p, said);
}

/// A [late close](super::open_element::LateCloses) straight after an element in code.
pub(super) fn parse_late_close(p: &mut Parser<'_>) {
    parse_closing_tag_from_code(p, true);
}

fn parse_closing_tag_from_code(p: &mut Parser<'_>, reported: bool) {
    p.bump_trivia();
    p.switch_mode(Mode::Tag);
    parse_stray_closing_tag(p, reported);
    p.switch_mode(Mode::Code);
}

impl Parser<'_> {
    /// Takes the closing tags at the cursor, in code, that close nothing, each with its one error.
    /// Returns whether there were any: a value or a `,` missing where one stands is the same
    /// mistake, and what follows it goes on with the code before it, as in `f(a </p>, b)`.
    pub(crate) fn take_closing_tags(&mut self) -> bool {
        let mut any = false;
        while self.at_any_closing_tag() {
            parse_closing_tag_in_code(self);
            any = true;
        }
        any
    }
}
