//! A value whose test starts with the words of another language, told from a line of text: `a and b ?
//! null : <p>x</p>`. In a block that produces markup two words that declare nothing are text (Language
//! specification → Markup → Text, rule 2), so what stands after them tells.

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, CodeTokens};
use crate::parser::tag_starts::TagStarts;
use crate::parser::{Parser, expr};

/// How much code of a value is read, in bytes. The elements in it don't count.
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
    const JOINS: [SyntaxKind; 2] = [SyntaxKind::AMP_AMP, SyntaxKind::PIPE_PIPE];
    let start = p.current_token_start();
    starts_in_words(p) && (goes_on_with_ternary(p, false) || shows_after(p, start, &JOINS))
}

/// Whether markup follows one of Laros's `operators` in the value at byte `at`, whatever language that's
/// written in. An operator in brackets, or in an element, chooses something else. **The value may stand
/// in parentheses, on lines of its own**, as React code is mostly laid out. With none around it, it ends
/// where a statement does.
pub(super) fn shows_after(p: &mut Parser<'_>, at: usize, operators: &[SyntaxKind]) -> bool {
    let mut code = CodeTokens::from(at);
    let mut tags = TagStarts::default();
    // The brackets open, those of them that stand around the whole value, and the braces among them.
    let (mut open, mut around, mut braces) = (0_usize, 0_usize, 0_usize);
    let (mut at_start, mut is_after_one, mut in_elements) = (true, false, 0);
    loop {
        let token = code.next(p);
        let is_over = open == 0 && token.starts_another(tags.last());
        if is_over || token.start - at - in_elements > LONGEST {
            return false;
        }
        if tags.starts_with(p, token) {
            if is_after_one {
                return true;
            }
            let Some(end) = p.end_of_element(token.start) else {
                return false;
            };
            in_elements += end - token.start;
            code.at = end;
            tags.pass(SyntaxKind::SLASH_GT);
            at_start = false;
            continue;
        }
        let kind = operator_in_laros(p, token, &tags);
        match kind {
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => open += 1,
            SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE | SyntaxKind::DOLLAR_L_BRACE => {
                open += 1;
                braces += 1;
            }
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET if open > 0 => open -= 1,
            SyntaxKind::R_BRACE if braces > 0 => {
                open = open.saturating_sub(1);
                braces -= 1;
            }
            SyntaxKind::SEMI if braces > 0 => {}
            SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::R_BRACE
            | SyntaxKind::SEMI
            | SyntaxKind::EOF => return false,
            _ => {}
        }
        at_start &= kind == SyntaxKind::L_PAREN;
        around = if at_start { open } else { around.min(open) };
        // The markup may be in parentheses, and Kotlin's `?:` is two tokens.
        let is_between = kind == SyntaxKind::L_PAREN
            || (kind == SyntaxKind::COLON && tags.last() == SyntaxKind::QUESTION);
        is_after_one =
            (open == around && operators.contains(&kind)) || (is_after_one && is_between);
        tags.pass(CodeTokens::last_kind(kind));
    }
}

/// The kind of `token`, which comes after what `tags` has read: that of `&&` or `||` for an `and` or an
/// `or` after a value.
fn operator_in_laros(p: &Parser<'_>, token: Ahead, tags: &TagStarts) -> SyntaxKind {
    match &p.text()[token.start..token.end] {
        "and" if !tags.at_value() => SyntaxKind::AMP_AMP,
        "or" if !tags.at_value() => SyntaxKind::PIPE_PIPE,
        _ => token.kind,
    }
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
