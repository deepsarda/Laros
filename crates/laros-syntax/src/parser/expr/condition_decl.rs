//! A condition that declares a variable, like `if (let user = find())` (`S176`). A declaration is a
//! statement, so it goes on the line above (Language specification → Expressions → Precedence,
//! rule 2).

use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::parser::expr::expect_expr_after;
use crate::parser::foreign::{After, Pair, Place, pair_at, parse_pair};
use crate::parser::stmt::ValueSite;
use crate::parser::{CompletedMarker, Parser};

/// The type and the name at the cursor that a `=` and a value follow, where an operand of a
/// condition starts. In `if (let)` and `if (let(a))`, `let` is a name like any other.
pub(super) fn declaration_at(p: &mut Parser<'_>) -> Option<Pair> {
    if !p.in_condition() {
        return None;
    }
    let pair = pair_at(p, 0, Place::Value(ValueSite::Body))?;
    let has_value = match pair.after {
        After::Value | After::ColonValue => true,
        After::Type(ty) => p.nth(ty.end) == SyntaxKind::EQ,
        After::BrokenType | After::End | After::Other => false,
    };
    has_value.then_some(pair)
}

/// Reads the declaration of `pair` at the cursor, through its value, as one error node with one
/// error. The node holds a `NAME_DEF`, so what the condition decides still knows the variable, and
/// the value, whose own mistakes still show.
pub(super) fn parse_declaration(p: &mut Parser<'_>, pair: Pair) -> CompletedMarker {
    let declaration = p.start();
    let from = p.checkpoint();
    // However it's written, it can't stand here: what else is wrong with it shows once it's moved.
    let (read, _) = p.quietly(|p| parse_pair(p, pair));
    p.eat(SyntaxKind::EQ);
    let written = if matches!(pair.after, After::ColonValue) {
        ":="
    } else {
        "="
    };
    let ctx = p.ctx().outside_condition();
    let value = p.with_ctx(ctx, |p| expect_expr_after(p, written));
    if value.is_some()
        && let Some(range) = p.span_since(from)
    {
        let name = p.quote(read.name);
        p.error_at(Code::S176, range, [name]);
    }
    declaration.complete(p, SyntaxKind::ERROR)
}
