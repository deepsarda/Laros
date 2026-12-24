//! JavaScript's `typeof a === "string"`, which Laros writes as `a is string` (Language specification →
//! Lexical structure → Operators and punctuation). The whole test is one mistake, told at its `typeof`: a
//! `===` in it needs no fix of its own.

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::closes::continues_value;
use crate::parser::expr::code_to_write::{operand_in, quote_operand_at, write_whole_in_advice};
use crate::parser::expr::foreign_infix::ends_value;

/// What a `typeof a` is compared with, ahead of the cursor.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser) struct Compared<'a> {
    /// The operator and the type's name.
    pub(in crate::parser) at: TextRange,
    negated: bool,
    /// The name, without its quotes.
    name: &'a str,
}

impl<'a> Compared<'a> {
    /// The comparison that goes on at byte `at`, behind the value, if one with a string alone does.
    pub(in crate::parser) fn at(p: &Parser<'a>, at: usize) -> Option<Self> {
        let operator = code_at(p, at);
        let negated = match operator.kind {
            SyntaxKind::EQ_EQ | SyntaxKind::REFUSED_EQ_EQ_EQ => false,
            SyntaxKind::BANG_EQ | SyntaxKind::REFUSED_BANG_EQ_EQ => true,
            _ => return None,
        };
        let name = code_at(p, operator.end);
        let after = code_at(p, name.end);
        let ends = after.break_before && !continues_value(after.kind, true);
        let is_whole = ends
            || ends_value(after.kind)
            || matches!(
                after.kind,
                SyntaxKind::AMP_AMP
                    | SyntaxKind::PIPE_PIPE
                    | SyntaxKind::QUESTION
                    | SyntaxKind::COLON
                    | SyntaxKind::NAME
            );
        (name.kind == SyntaxKind::STRING_CLOSE && is_whole).then(|| Self {
            at: range_usize(operator.start, name.end),
            negated,
            name: p.text()[name.start..name.end].trim_matches(['"', '\'', '`']),
        })
    }

    /// The same test of `value` in Laros. `None` for a name that says less than Laros's types do, like
    /// `"object"`.
    pub(in crate::parser) fn test_of(self, value: &str) -> Option<String> {
        let name = self.name;
        match name {
            "string" | "number" | "boolean" if self.negated => {
                Some(format!("!({value} is {name})"))
            }
            "string" | "number" | "boolean" => Some(format!("{value} is {name}")),
            "undefined" if self.negated => Some(format!("{value} != null")),
            "undefined" => Some(format!("{value} == null")),
            _ => None,
        }
    }
}

/// The advice for the `typeof` at `word`, whose value of `kind` at `operand` was read last. A comparison
/// behind it is part of that one error.
pub(super) fn test_instead(
    p: &mut Parser<'_>,
    word: TextRange,
    operand: TextRange,
    kind: SyntaxKind,
) -> Arg {
    let cursor = p.current_token_start();
    let compared = Compared::at(p, cursor);
    p.make_part_of_error(compared.map(|compared| compared.at));
    let test = compared.and_then(|compared| {
        let test = compared.test_of(&operand_in(p, operand, kind))?;
        Some((word.cover(compared.at), test))
    });
    if let Some((whole, test)) = test {
        write_whole_in_advice(p, whole, word, &test);
        Arg::Note(NoteId::WriteTheCode, [Arg::Text(test.into())].into())
    } else {
        Arg::Note(
            NoteId::TestTheTypeWithIs,
            [quote_operand_at(p, operand, kind)].into(),
        )
    }
}
