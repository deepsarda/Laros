//! A value in braces of its own where it goes into a text, as Vue, Angular and Handlebars write one:
//! `@{{ price }}`, `@{{ price + 1 }}`. In code, only a map has braces around it, and none can stand in a text
//! (Language specification → Lexical structure → Literals → Strings, rule 2). So the value was meant, and
//! it's read as if it stood there without them.
//!
//! **Braces that hold what a map does are a map's**: nothing, a `:` behind the first key, or a `,`. So are
//! those with something behind them, as in `@{{ "a": 1 }.length}`.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::messages::S191;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::tag_starts::TagStarts;

/// Braces around a value, straight in an `@{ }`: all that it holds.
#[derive(Debug, Clone, Copy)]
struct InnerBraces {
    /// From the first `{` to the last `}`: `@{{{ name }}}` has two pairs.
    all: TextRange,
    /// What's between the innermost pair.
    inside: TextRange,
    /// The value there, without the blanks around it.
    value: TextRange,
}

/// Reads the code of an `@{ }` in a text with `read`, from after its `@{` to before its `}`. If that's a value
/// in braces, `read` gets the value alone, and the braces are one error.
pub(crate) fn without_inner_braces<R>(
    p: &mut Parser<'_>,
    read: impl FnOnce(&mut Parser<'_>) -> R,
) -> R {
    let Some(InnerBraces { all, inside, value }) = inner_braces(p) else {
        return read(p);
    };
    bump_as_error(p, SyntaxKind::L_BRACE, inside.start());
    let result = read(p);
    bump_as_error(p, SyntaxKind::R_BRACE, all.end());
    let value = p.quote(value);
    let inside = &p.text()[inside];
    // A line's last comment would take the `}` along, so what's on several lines keeps them all.
    let kept = if inside.contains('\n') {
        inside
    } else {
        inside.trim()
    };
    p.error_with_unsafe_fix(S191::TwoPairs { value }, all, all, kept);
    result
}

/// The braces at the cursor, if they hold one value and nothing stands between them and the `}` of the `@{ }`.
///
/// The strings, the elements and the brackets in the value are read whole, and what's found of them is kept. So
/// where braces of this kind stand in each other's strings, none of the text is read again for each.
fn inner_braces(p: &mut Parser<'_>) -> Option<InnerBraces> {
    if !p.at(SyntaxKind::L_BRACE) {
        return None;
    }
    let start = p.current_token_start();
    let mut tags = TagStarts::after(SyntaxKind::AT_BRACE);
    let mut pairs = 0_usize;
    let mut inside_start = start;
    let mut token = code_at(p, start);
    while token.kind == SyntaxKind::L_BRACE {
        pairs += 1;
        inside_start = token.end;
        tags.pass(token.kind);
        token = code_at(p, inside_start);
    }

    let value_start = token.start;
    let mut value_end = value_start;
    // The `?`s whose `:` hasn't come: JavaScript's `a ? b : c`.
    let mut questions = 0_usize;
    while token.kind != SyntaxKind::R_BRACE {
        let ends_value = match token.kind {
            SyntaxKind::COLON => {
                questions = questions.checked_sub(1)?;
                false
            }
            SyntaxKind::QUESTION => {
                questions += 1;
                false
            }
            SyntaxKind::EOF
            | SyntaxKind::COMMA
            | SyntaxKind::SEMI
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET => true,
            // A closing tag is the one of the element around an `@{ }` that was left open.
            _ => token.starts_another(tags.last()) || p.closing_tag_at(token.start).is_some(),
        };
        if ends_value {
            return None;
        }
        value_end = p.pass_unit(token, &mut tags);
        token = code_at(p, value_end);
    }
    let inside_end = token.start;
    for _ in 1..pairs {
        token = code_at(p, token.end);
        if token.kind != SyntaxKind::R_BRACE {
            return None;
        }
    }
    let end = token.end;
    let is_all = value_start < value_end && code_at(p, end).kind == SyntaxKind::R_BRACE;
    is_all.then(|| InnerBraces {
        all: range_usize(start, end),
        inside: range_usize(inside_start, inside_end),
        value: range_usize(value_start, value_end),
    })
}

/// Takes the braces of `kind` from the cursor to byte `end` as an error node.
fn bump_as_error(p: &mut Parser<'_>, kind: SyntaxKind, end: TextSize) {
    let m = p.start();
    while p.at(kind) && p.current_range().start() < end {
        p.bump();
    }
    m.complete_unless_empty(p, SyntaxKind::ERROR);
}
