//! A value whose test starts with the words of another language, told from a line of text: `a and b ?
//! null : <p>x</p>`. In a block that produces markup two words that declare nothing are text (Language
//! specification → Markup → Text, rule 2), so what stands after them tells.

use crate::SyntaxKind;
use crate::parser::ahead::CodeTokens;
use crate::parser::tag_starts::TagStarts;
use crate::parser::{Parser, expr};

/// How much code of a value is read, in bytes. The elements in it don't count.
const LONGEST: usize = 256;

/// Whether a value stands at the cursor that a `? … :` chooses by such a test. **A blank is before
/// its `?`**, as none is before a question's: `Tea or coffee? Ask: …` is text.
pub(super) fn at_choice(p: &mut Parser<'_>) -> bool {
    starts_in_words(p) && goes_on_with_ternary(p, true)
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
        if let Some(end) = code.pass_element(p, token, &tags) {
            if has_question && !token.break_before {
                return true; // `a ? <p>x</p>` may lack its `:`
            }
            in_elements += end - token.start;
            tags.pass(SyntaxKind::SLASH_GT);
            continue;
        }
        match token.kind {
            SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::AT_BRACE => open += 1,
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
