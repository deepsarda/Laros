//! A value whose test starts with the words of another language, told from a line of text: `a and b ?
//! null : <p>x</p>`. In a block that produces markup two words that declare nothing are text (Language
//! specification → Markup → Text, rule 2), so what stands after them tells.

use crate::SyntaxKind;
use crate::parser::ahead::CodeTokens;
use crate::parser::loop_text::Tokens;
use crate::parser::tag_starts::TagStarts;
use crate::parser::{Parser, expr};

/// How much code of a line is read, in bytes. The elements in it don't count.
const LONGEST: usize = 256;

/// Whether a value stands at the cursor that a `? … :` chooses by such a test. **A blank is before
/// its `?`**, as none is before a question's: `Tea or coffee? Ask: …` is text.
pub(super) fn at_choice(p: &mut Parser<'_>) -> bool {
    starts_in_words(p) && goes_on_with_ternary(p, true)
}

/// Whether what a `return` before the cursor gives starts with such a test and shows something by it.
/// Only a value can stand there, so a `?` tells without a blank, and markup after an `and` or an `or`
/// tells too.
pub(super) fn at_choice_to_return(p: &mut Parser<'_>) -> bool {
    let start = p.current_token_start();
    starts_in_words(p) && (goes_on_with_ternary(p, false) || shows_after(p, start, &["&&", "||"]))
}

/// Whether markup follows one of Laros's `operators` in the value at byte `at`, on its line, whatever
/// language the operator is written in.
pub(super) fn shows_after(p: &Parser<'_>, at: usize, operators: &[&str]) -> bool {
    let line = own_line(&p.text()[at..]);
    let pieces = p.pieces_in(at..at + line.len());
    let value = Tokens::of(&pieces);
    let value = value.after(&["("]).unwrap_or(value);
    value.has_markup_after(operators)
}

/// The start of `text` up to the end of its line, or as much of a longer one as is read.
fn own_line(text: &str) -> &str {
    let mut chars = text.char_indices();
    let end = chars.find(|&(at, c)| c == '\n' || at >= LONGEST);
    end.map_or(text, |(at, _)| &text[..at])
}

/// Whether a word that stands for an operator elsewhere starts what's at the cursor, or follows its
/// first word: `not a`, `a and b`, `5 in l`.
fn starts_in_words(p: &mut Parser<'_>) -> bool {
    expr::at_foreign_word(p) || (p.at(SyntaxKind::NUMBER) && expr::is_infix_word(p, 1))
}

/// Whether the statement at the cursor has a `?` outside brackets with a value after it, up to a `:`,
/// or with markup after it on its line. If it `needs_blank`, one that touches what's before it doesn't
/// count.
fn goes_on_with_ternary(p: &mut Parser<'_>, needs_blank: bool) -> bool {
    let start = p.current_token_start();
    let mut code = CodeTokens::from(start);
    let mut tags = TagStarts::default();
    let (mut open, mut has_question, mut in_elements) = (0_usize, false, 0);
    loop {
        let token = code.next(p);
        let is_after_question = has_question && tags.last() == SyntaxKind::QUESTION;
        let is_over = open == 0 && !is_after_question && token.starts_another(tags.last());
        if is_over || token.start - start - in_elements > LONGEST {
            return false;
        }
        if let Some(end) = p.end_of_element_in_code(token, &tags) {
            if has_question && !token.break_before {
                return true; // `a ? <p>x</p>` may lack its `:`
            }
            in_elements += end - token.start;
            code.at = end;
            tags.pass(SyntaxKind::SLASH_GT);
            continue;
        }
        match token.kind {
            SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::AT_BRACE
            | SyntaxKind::DOLLAR_L_BRACE => open += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE if open > 0 => {
                open -= 1;
            }
            SyntaxKind::QUESTION if open == 0 => {
                let is_blank = p.text()[..token.start].ends_with([' ', '\t', '\r', '\n']);
                has_question |= is_blank || !needs_blank;
            }
            SyntaxKind::COLON if open == 0 => return has_question,
            SyntaxKind::COMMA | SyntaxKind::SEMI if open == 0 => return false,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE | SyntaxKind::EOF => {
                return false;
            }
            _ => {}
        }
        tags.pass(CodeTokens::last_kind(token.kind));
    }
}
