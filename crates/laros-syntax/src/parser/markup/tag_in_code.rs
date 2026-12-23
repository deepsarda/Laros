//! Closing tags met in code, which no code can hold: one that closes nothing, wherever it stands
//! among statements or in brackets, and the brackets that one for an element open around the code
//! cuts short (Language specification → Markup → Tags, rule 5; Compiler → 10. The front end → The
//! parser → Recovery, rule 1).

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::{Nest, Parser};

use super::closing::parse_stray_closing_tag;

/// The brackets that the last closing tag to end the code around it left open.
#[derive(Debug, Default)]
pub(crate) struct CutBrackets {
    /// Where the closing tag starts.
    tag: usize,
    /// Where each of them stands and what closes it, innermost first.
    open: Vec<(TextRange, SyntaxKind)>,
}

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

    /// [`Self::take_closing_tags`] where an item of a list would start. What stands there is that
    /// item's mistake, so the `,` after it, if one follows, is taken as the item's own.
    pub(crate) fn take_closing_tags_for_item(&mut self) -> bool {
        let any = self.take_closing_tags();
        if any {
            self.eat(SyntaxKind::COMMA);
        }
        any
    }

    /// Records that the innermost bracket, when it's the one at `open`, was left open at the
    /// closing tag at the cursor, if one is what ends the code there.
    pub(in crate::parser) fn note_cut_bracket(&mut self, open: TextRange) {
        let innermost = self.nest.last().filter(|innermost| innermost.at == open);
        let Some(close) = innermost.and_then(|innermost| innermost.nest.close()) else {
            return;
        };
        if !self.closing_tag_ends_code() {
            return;
        }
        let (_, tag, _) = self.raw_token(0);
        if self.cut_brackets.tag != tag {
            self.cut_brackets = CutBrackets {
                tag,
                open: Vec::new(),
            };
        }
        self.cut_brackets.open.push((open, close));
    }

    /// Takes, in code straight after the closing tag at byte `tag`, the closes of the brackets it
    /// cut short, in one error node: in `<p>@{g(a </p>)}` the `)` and the `}` close what stands
    /// before the tag. The error at the outermost bracket stands for them, and for each bracket
    /// that one of them closes. Only those on the tag's line.
    pub(super) fn take_cut_closes(&mut self, tag: usize) {
        if self.cut_brackets.tag != tag {
            return;
        }
        let brackets = std::mem::take(&mut self.cut_brackets.open);
        let run = self.start();
        for (place, &(open, close)) in brackets.iter().enumerate() {
            let (kind, at, starts_line) = self.raw_token(0);
            if kind != close
                || starts_line
                || (close == SyntaxKind::R_BRACE && self.closes_block_on_its_line(at))
            {
                break;
            }
            self.bump();
            if place + 1 < brackets.len() {
                self.make_part_of_error([open]);
            }
        }
        run.complete_unless_empty(self, SyntaxKind::ERROR);
    }

    /// Whether the `}` at byte `at` is most likely that of the block around the cursor: the block
    /// opened on its line, and no other `}` follows there.
    fn closes_block_on_its_line(&mut self, at: usize) -> bool {
        let mut around = self.nest.iter().rev();
        let Some(block) = around.find(|open| open.nest == Nest::Block) else {
            return false;
        };
        let opened = usize::from(block.at.start());
        let next_line = self.next_line(at);
        if self.next_line(opened) != next_line {
            return false;
        }
        let line_end = self.line_starts.get(next_line).copied();
        let line_end = line_end.unwrap_or(self.text().len());
        !self.text()[at + 1..line_end].contains('}')
    }
}
