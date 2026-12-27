//! A variable that's made in a test, like `if (let user = find())` or `while let Some(line) = next()`
//! (`S176`). A declaration is a statement, so it goes on the line above (Language specification →
//! Expressions → Precedence, rule 2).

use laros_diagnostics::{Message, messages::S176};

use crate::SyntaxKind;
use crate::parser::expr::expect_expr_after;
use crate::parser::foreign::{TypeNames, at_colon_eq, is_declaring_word, type_at};
use crate::parser::{CompletedMarker, HeaderEnd, Parser, decls};

/// Whether a variable is made at the cursor, where an operand of a condition starts: a type, a `mut` or a
/// `let`, a name and a `=`, or a name and a `:=`. In `if (let)` and `if (let(a))`, `let` is a name like any
/// other. What stands before `b` in `a ?? b = c` is a value, and so is the `ready` of `assert ready` with
/// `x = 1` on the line below.
pub(super) fn at_declaration(p: &mut Parser<'_>) -> bool {
    if !p.in_condition() {
        return false;
    }
    let has_word = p.at(SyntaxKind::KW_MUT) || is_declaring_word(p, 0);
    let word = usize::from(has_word);
    let ty = type_at(p, word, TypeNames::Any).filter(|ty| {
        p.nth(ty.end) == SyntaxKind::NAME && p.nth(ty.end - 1) != SyntaxKind::QUESTION_QUESTION
    });
    let name = ty.map_or(word, |ty| ty.end);
    p.nth(name) == SyntaxKind::NAME
        && (name == 0 || !p.nth_break_before(name))
        && match p.nth(name + 1) {
            SyntaxKind::EQ => name > 0,
            SyntaxKind::COLON => has_word || at_colon_eq(p, name + 1),
            _ => false,
        }
}

/// Reads the declaration [at the cursor](at_declaration), through its value, as one mistake. An error that
/// its value is missing stands for that.
pub(super) fn parse_declaration(p: &mut Parser<'_>) -> CompletedMarker {
    let from = p.checkpoint();
    let (declaration, has_value) = read_declaration(p);
    let is_said = !has_value && p.found_mistake_since(from);
    if let Some(range) = p.span_since(from).filter(|_| !is_said) {
        p.error_at(S176::Variable {}, range);
    }
    declaration
}

/// Whether the `let` of `if let` and `while let` stands at the cursor, behind the keyword.
pub(crate) fn at_let(p: &mut Parser<'_>) -> bool {
    p.at_contextual_kw("let") && p.nth(1) == SyntaxKind::NAME
}

/// Reads the rest of an `if let` or a `while let` up to its block, from [its `let`](at_let) on. The two
/// words are the mistake.
pub(crate) fn parse_let(p: &mut Parser<'_>) -> HeaderEnd {
    let word = p.current_range();
    let keyword = p.last_token_range().unwrap_or(word);
    let message: Message = if &p.text()[keyword] == "while" {
        S176::WhileLet {}.into()
    } else {
        S176::IfLet {}.into()
    };
    p.error_at(message, keyword.cover(word));
    p.bare_header(|p| {
        read_declaration(p);
    });
    HeaderEnd::Broken
}

/// Reads a declaration through its value, as one error node, and returns whether it has one. The names in
/// front of its `=` that start as a variable's are declared, so what the test decides still knows them.
fn read_declaration(p: &mut Parser<'_>) -> (CompletedMarker, bool) {
    let declaration = p.start();
    loop {
        let is_variable = p.at(SyntaxKind::NAME)
            && p.current_text().starts_with(char::is_lowercase)
            && !is_declaring_word(p, 0)
            && p.nth(1) != SyntaxKind::DOT;
        if is_variable {
            decls::parse_name_def(p);
        } else {
            p.bump();
        }
        let ends = matches!(
            p.current(),
            SyntaxKind::EQ | SyntaxKind::L_BRACE | SyntaxKind::EOF
        );
        if ends || p.current_break_before() {
            break;
        }
    }
    let ctx = p.ctx().outside_condition();
    let has_value =
        p.eat(SyntaxKind::EQ) && p.with_ctx(ctx, |p| expect_expr_after(p, "=")).is_some();
    (declaration.complete(p, SyntaxKind::ERROR), has_value)
}
