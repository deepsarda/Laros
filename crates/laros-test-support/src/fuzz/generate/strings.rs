//! Strings of one line and of several, plain and tagged, with text, escapes and holes (Language
//! specification → Lexical structure → Strings).

use super::Writer;

impl Writer<'_> {
    pub(super) fn string_literal(&mut self, depth: u32) {
        if self.rng.one_in(12) {
            self.text("sql");
        }
        if !self.is_on_one_line() && self.rng.one_in(5) {
            self.multi_line_string(depth);
        } else {
            self.text("\"");
            self.string_parts(depth);
            self.close("\"");
        }
    }

    /// The text of a string of one line. The code of a hole stays on that line.
    fn string_parts(&mut self, depth: u32) {
        for _ in 0..self.rng.below(5) {
            match self.rng.below(6) {
                0 | 1 => {
                    let word = self.string_word();
                    self.text(word);
                }
                2 => {
                    let escape = self.escape();
                    self.text(escape);
                }
                3 => self.string_hole(depth),
                _ => self.text(" "),
            }
        }
    }

    fn string_hole(&mut self, depth: u32) {
        self.text("${");
        self.on_one_line(|w| w.expr(depth.saturating_sub(1)));
        self.close("}");
    }

    /// A `"""` string: each line of its text starts with the indentation of the closing line,
    /// so all of them share it.
    fn multi_line_string(&mut self, depth: u32) {
        self.text("\"\"\"");
        for _ in 0..self.rng.below(4) {
            self.newline();
            if self.rng.one_in(4) {
                self.text("\"quoted\" and \"\" inside ");
            }
            self.string_parts(depth);
        }
        if self.rough(6) {
            self.text("text before the end");
        } else {
            self.newline();
        }
        self.close("\"\"\"");
    }
}
