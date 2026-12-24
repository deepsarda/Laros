//! Where the value of a hole ends whose `}` was forgotten: `id` in `"/@{id#top"`, `w` in
//! `"width: @{w; color: red"`.
//!
//! **It's the first operand, with its members, its calls and its indexes.** What stands after that may be
//! code or text, and only the `}` would tell: `edit` in `"/@{id/edit"` is a word of the address. Read as
//! text, none of it has an error beside the missing `}`. An `if`, a `match` or a `=>` makes all its parts
//! one value, and so does a string further on: its quotes are none that end a text.
//!
//! **Constants may come before it**, as in `@{string s = f(id); s + "!"}`, each up to its `;` (Language
//! specification → Markup → Inserting values). A `;` after anything else is the text's.

use crate::SyntaxKind;
use crate::parser::closes::continues_value;

/// What the code of a hole holds, as far as it was read. The caller tells where the last string in it
/// ends: nothing before that place ends the value.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct HoleValue {
    /// How many `(` and `[` are open.
    brackets: usize,
    /// Where its first operand ends, once something else follows.
    operand_end: Option<usize>,
    /// Where something stands that no value goes on with.
    broken_at: Option<usize>,
    /// It has an `if`, a `match` or a `=>`.
    is_compound: bool,
    /// It has a `?` that may be JavaScript's `a ? b : c`, whose `:` didn't come yet.
    asks: bool,
    /// It has a `=`, so it's a constant, and the value comes after its `;`.
    is_constant: bool,
}

/// The next token of a hole's code.
#[derive(Debug, Clone, Copy)]
pub(super) struct NextToken {
    pub(super) kind: SyntaxKind,
    pub(super) start: usize,
    /// Where the token before it ends.
    pub(super) last_end: usize,
    /// It stands after a finished value.
    pub(super) after_value: bool,
    /// It opens another hole: an `@{`, or the `{` of a `${`.
    pub(super) opens_hole: bool,
    /// The first letter of a name touches its end.
    pub(super) before_name: bool,
}

impl HoleValue {
    /// Where the value ends, in code read up to byte `read` whose last string ends at byte `strings`.
    pub(super) fn end(&self, strings: usize, read: usize) -> usize {
        self.operand_end
            .filter(|&end| end >= strings)
            .unwrap_or(read)
    }

    /// Whether something was read that no value goes on with, since the last string ended at byte
    /// `strings`.
    pub(super) fn is_broken(&self, strings: usize) -> bool {
        self.broken_at.is_some_and(|at| at >= strings)
    }

    /// Goes on past `next`, which is no string.
    pub(super) fn pass(&mut self, next: NextToken, strings: usize) {
        if next.kind == SyntaxKind::SEMI && self.is_constant && self.brackets == 0 {
            *self = Self::default();
            return;
        }
        let goes_on = if self.brackets > 0 {
            self.pass_in_brackets(next)
        } else if next.after_value {
            self.pass_after_value(next, strings)
        } else {
            self.pass_at_value(next.kind)
        };
        if !goes_on && !self.is_broken(strings) {
            self.is_compound = false;
            self.end_operand(next, strings);
            self.broken_at = Some(next.start);
        }
    }

    /// Each returns whether the value goes on with the token.
    const fn pass_in_brackets(&mut self, next: NextToken) -> bool {
        match next.kind {
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => self.brackets += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET => self.brackets -= 1,
            SyntaxKind::SEMI => return false,
            _ => return !(next.opens_hole && next.after_value),
        }
        true
    }

    const fn pass_at_value(&mut self, kind: SyntaxKind) -> bool {
        match kind {
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => self.brackets += 1,
            SyntaxKind::KW_IF | SyntaxKind::KW_MATCH => self.is_compound = true,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::SEMI => return false,
            _ => {}
        }
        true
    }

    fn pass_after_value(&mut self, next: NextToken, strings: usize) -> bool {
        match next.kind {
            SyntaxKind::DOT | SyntaxKind::QUESTION_DOT => return next.before_name,
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => {
                self.brackets += 1;
                // The words in brackets after a blank are a text's: `"@{name (admin)"`.
                if next.start > next.last_end {
                    self.end_operand(next, strings);
                }
            }
            // Of a `match`, or of a record's fields.
            SyntaxKind::L_BRACE => return !next.opens_hole,
            SyntaxKind::KW_ELSE => return self.is_compound,
            SyntaxKind::FAT_ARROW => self.is_compound = true,
            // Python's `a if b else c`.
            SyntaxKind::KW_IF => {
                self.end_operand(next, strings);
                self.is_compound = true;
            }
            SyntaxKind::COLON => return std::mem::take(&mut self.asks),
            // The type and the name before it are two names, which no value has.
            SyntaxKind::EQ => {
                self.end_operand(next, strings);
                self.broken_at = None;
                self.is_constant = true;
            }
            kind if continues_value(kind, false) => {
                self.asks |= kind == SyntaxKind::QUESTION;
                self.end_operand(next, strings);
            }
            _ => return false,
        }
        true
    }

    /// Has the first operand end before `next`, unless it ended already or is part of more.
    fn end_operand(&mut self, next: NextToken, strings: usize) {
        let ended = self.operand_end.is_some_and(|end| end >= strings);
        if !ended && !self.is_compound {
            self.operand_end = Some(next.last_end);
        }
    }
}
