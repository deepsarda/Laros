//! What writes one text, piece by piece: its line breaks and indentation, the spice and the
//! dropped closers of a rough one, and the names each vocabulary gives.

use crate::fuzz::Rng;
use crate::fuzz::smooth_words::{
    OF_OTHER_LANGUAGES, SLIPS, SMOOTH_ATTRIBUTES, SMOOTH_CASES, SMOOTH_ESCAPES, SMOOTH_NUMBERS,
    SMOOTH_STRING_WORDS, SMOOTH_TYPE_NAMES, SMOOTH_VALUE_NAMES,
};
use crate::fuzz::words::{
    ATTRIBUTES, CASES, NUMBERS, SPICE, STRING_ESCAPES, TEXT_WORDS, TYPE_NAMES, VALUE_NAMES,
};

use super::Roughness;

/// The line break a text uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineBreaks {
    Lf,
    CrLf,
    /// Each break chosen at random among `\n`, `\r\n` and a lone `\r`.
    Mixed,
}

/// Writes one text, drawing every choice from its [`Rng`].
pub(super) struct Writer<'r> {
    pub(super) rng: &'r mut Rng,
    pub(super) out: String,
    breaks: LineBreaks,
    pub(super) indent: usize,
    indent_unit: &'static str,
    pub(super) roughness: Roughness,
    /// The length past which no more items or statements start.
    budget: usize,
    /// How many blocks and holes kept on one line the text is inside. A line break can't stand
    /// in the hole of a one-line string or of a quoted attribute value (Language specification
    /// → Lexical structure → Strings, rule 5), so there a `;` separates two statements.
    one_line: u32,
    /// Whether the statements being written stand in a loop that `break` leaves.
    pub(super) in_loop: bool,
    /// Whether the statements being written stand in an `after response` block, and in no lambda and
    /// no function inside it, which have a `return` of their own.
    pub(super) in_after_response: bool,
    /// Whether what's being written stands in a `test`, where `assert`, `mock` and `provide` are
    /// no names.
    pub(super) in_test: bool,
    /// Whether what's being written stands in an index of a smooth text. That's a number or a map's
    /// key, and `Markup` is neither (Types → Collections), so no element is written there, nor in a
    /// call inside it.
    pub(super) in_index: bool,
    /// Whether the block being written holds a list of lines (`Lines(X)`), so a `;` may end it.
    holds_lines: bool,
}

impl<'r> Writer<'r> {
    pub(super) fn new(rng: &'r mut Rng, roughness: Roughness) -> Self {
        let breaks = match rng.below(10) {
            0..=6 => LineBreaks::Lf,
            7 | 8 => LineBreaks::CrLf,
            _ if roughness.is_smooth() => LineBreaks::Lf,
            _ => LineBreaks::Mixed,
        };
        let indent_unit = *rng.pick(&["  ", "  ", "  ", "    ", "\t", " \t"]);
        let budget = *rng.pick(&[120, 300, 600, 1200, 2400]);
        Self {
            rng,
            out: String::new(),
            breaks,
            indent: 0,
            indent_unit,
            roughness,
            budget,
            one_line: 0,
            in_loop: false,
            in_after_response: false,
            in_test: false,
            in_index: false,
            holds_lines: false,
        }
    }

    /// Whether the text is as long as it was to get: no more items or statements start.
    pub(super) fn full(&self) -> bool {
        self.out.len() >= self.budget
    }

    /// Whether the text is far past its length: a value there is written as short as it can be.
    pub(super) fn overfull(&self) -> bool {
        self.out.len() >= 2 * self.budget
    }

    /// `true` one time in `n` in a rough text, and never in a smooth one: for a form the
    /// grammar refuses.
    pub(super) fn rough(&mut self, n: usize) -> bool {
        !self.roughness.is_smooth() && self.rng.one_in(n)
    }

    /// Whether a `return` can stand here: an `after response` block has none (Language specification
    /// → Statements → after, `after response` rule 3), but a rough text may.
    pub(super) fn takes_return(&self) -> bool {
        !self.in_after_response || !self.roughness.is_smooth()
    }

    /// One of `items`.
    pub(super) fn pick(&mut self, items: &'static [&'static str]) -> &'static str {
        items[self.rng.below(items.len())]
    }

    /// Writes `piece`, then perhaps a piece of spice.
    pub(super) fn text(&mut self, piece: &str) {
        self.out.push_str(piece);
        if self.roughness.spice_per_mille > 0 && self.rng.per_mille(self.roughness.spice_per_mille)
        {
            let spice = self.pick(SPICE);
            self.out.push_str(spice);
        }
    }

    /// Writes a closer, unless the roughness leaves it out.
    pub(super) fn close(&mut self, closer: &str) {
        if self.roughness.drop_per_mille == 0 || !self.rng.per_mille(self.roughness.drop_per_mille)
        {
            self.text(closer);
        }
    }

    /// A line break, then the indentation of the current depth; one space where the text stays
    /// on its line.
    pub(super) fn newline(&mut self) {
        if self.is_on_one_line() {
            self.out.push(' ');
            return;
        }
        let brk = match self.breaks {
            LineBreaks::Lf => "\n",
            LineBreaks::CrLf => "\r\n",
            LineBreaks::Mixed => *self.rng.pick(&["\n", "\n", "\r\n", "\r"]),
        };
        self.out.push_str(brk);
        for _ in 0..self.indent {
            self.out.push_str(self.indent_unit);
        }
    }

    /// Whether a line break can't stand here.
    pub(super) const fn is_on_one_line(&self) -> bool {
        self.one_line > 0
    }

    /// What `write` writes, kept on one line.
    pub(super) fn on_one_line(&mut self, write: impl FnOnce(&mut Self)) {
        self.one_line += 1;
        write(self);
        self.one_line -= 1;
    }

    /// What starts one item of a list of lines (`Lines(X)`): a line break, and on one line a `;`
    /// before every item but the first. Over lines, an item now and then ends with a `;`, a comment
    /// or a blank line too.
    pub(super) fn start_line(&mut self, first: bool) {
        self.holds_lines = true;
        if !first && (self.is_on_one_line() || self.may_end_with_a_semicolon(20)) {
            self.text(";");
        }
        if !self.is_on_one_line() {
            if self.rng.one_in(30) {
                self.text(" <!-- at the line's end -->");
            }
            if self.rng.one_in(12) {
                self.blank_line();
            }
        }
        self.newline();
    }

    /// The block being written ends with a `,`, so no `;` comes after it.
    pub(super) const fn ends_with_a_comma(&mut self) {
        self.holds_lines = false;
    }

    /// Now and then, whether the item just written gets a `;`. A comment on its own is no item, and
    /// after it the `;` would end nothing.
    fn may_end_with_a_semicolon(&mut self, one_in: usize) -> bool {
        self.rng.one_in(one_in) && !self.out.ends_with("-->")
    }

    /// A line break with no indentation after it.
    pub(super) fn blank_line(&mut self) {
        let indent = std::mem::take(&mut self.indent);
        self.newline();
        self.indent = indent;
    }

    /// Where a line may break inside a statement: after a `,`, an `=`, or an operator. Now and
    /// then a break and one more level of indentation, else one space.
    pub(super) fn space_or_break(&mut self) {
        if self.rng.one_in(60) {
            self.text(" <!-- in between -->");
        }
        if !self.is_on_one_line() && self.rng.one_in(12) {
            self.indent += 1;
            self.newline();
            self.indent -= 1;
        } else {
            self.text(" ");
        }
    }

    /// Items separated by commas, `write` called with each one's number.
    pub(super) fn comma_list(&mut self, count: usize, mut write: impl FnMut(&mut Self, usize)) {
        for i in 0..count {
            if i > 0 {
                self.text(",");
                self.space_or_break();
            }
            write(self, i);
        }
        if count > 0 && self.rng.one_in(20) {
            self.text(",");
        }
    }

    /// A `{ ... }` around what `write` writes, one level deeper: over lines, or now and then on
    /// one line.
    pub(super) fn block(&mut self, write: impl FnOnce(&mut Self)) {
        self.text("{");
        self.block_after_brace(write);
    }

    /// The rest of a block whose `{` is written.
    fn block_after_brace(&mut self, write: impl FnOnce(&mut Self)) {
        let on_one_line = self.rng.one_in(8);
        self.one_line += u32::from(on_one_line);
        self.indent += 1;
        let around = std::mem::replace(&mut self.holds_lines, false);
        write(self);
        if std::mem::replace(&mut self.holds_lines, around) && self.may_end_with_a_semicolon(15) {
            self.text(";");
        }
        self.indent -= 1;
        self.newline();
        self.close("}");
        self.one_line -= u32::from(on_one_line);
    }

    /// `rough`, or `smooth` in a smooth text.
    pub(super) fn vocabulary(
        &self,
        rough: &'static [&'static str],
        smooth: &'static [&'static str],
    ) -> &'static [&'static str] {
        if self.roughness.is_smooth() {
            smooth
        } else {
            rough
        }
    }

    /// The name of a value. In a smooth text, one in three looks like a keyword and is none.
    pub(super) fn value_name(&mut self) -> &'static str {
        if self.roughness.is_smooth() && self.rng.one_in(3) {
            let words = *self.rng.pick(&[SLIPS, OF_OTHER_LANGUAGES]);
            return self.pick(words);
        }
        self.pick(self.vocabulary(VALUE_NAMES, SMOOTH_VALUE_NAMES))
    }

    pub(super) fn number(&mut self) -> &'static str {
        self.pick(self.vocabulary(NUMBERS, SMOOTH_NUMBERS))
    }

    pub(super) fn escape(&mut self) -> &'static str {
        self.pick(self.vocabulary(STRING_ESCAPES, SMOOTH_ESCAPES))
    }

    pub(super) fn string_word(&mut self) -> &'static str {
        self.pick(self.vocabulary(TEXT_WORDS, SMOOTH_STRING_WORDS))
    }

    pub(super) fn type_name(&mut self) -> &'static str {
        self.pick(self.vocabulary(TYPE_NAMES, SMOOTH_TYPE_NAMES))
    }

    /// The name of a union's case.
    pub(super) fn case_name(&mut self) -> &'static str {
        self.pick(self.vocabulary(CASES, SMOOTH_CASES))
    }

    /// Up to two attributes of a declaration, each on the declaration's line or its own.
    pub(super) fn attributes(&mut self) {
        for _ in 0..self.rng.below(3) {
            let attribute = self.pick(self.vocabulary(ATTRIBUTES, SMOOTH_ATTRIBUTES));
            self.text(attribute);
            if self.rng.one_in(2) {
                self.text(" ");
            } else {
                self.newline();
            }
        }
    }

    /// `@allow`, which any declaration takes, on the declaration's line or its own.
    pub(super) fn allow(&mut self) {
        self.text("@allow(longName, \"kept for later\")");
        if self.rng.one_in(2) {
            self.text(" ");
        } else {
            self.newline();
        }
    }

    pub(super) fn comment(&mut self) {
        match self.rng.below(6) {
            0 => self.text("<!-- a note -->"),
            1 if !self.is_on_one_line() => {
                self.text("<!-- spans");
                self.newline();
                self.text("   lines -->");
            }
            2 => self.text("<!-- outer <!-- inner --> still outer -->"),
            3 => self.text("<!-- \"quotes\" and { -->"),
            4 => self.text("<!-- names `x` and <p> -->"),
            _ => self.text("<!---->"),
        }
    }

    /// Now and then a comment, and a line break after it, before a declaration or a statement.
    pub(super) fn comment_above(&mut self, one_in: usize) {
        if self.rng.one_in(one_in) {
            self.comment();
            self.newline();
        }
    }
}
