//! What stands before an operator that runs its right side only sometimes, as `open` does in
//! `open && count++`, and the condition that an `if` has in its place (Language specification → Lexical
//! structure → Operators and punctuation).

use laros_base::TextRange;
use laros_diagnostics::enough_to_show;

use crate::SyntaxKind;
use crate::parser::expr::code_to_write::{is_operand, whole_in};
use crate::parser::{CompletedMarker, Parser};

/// The left side of an `&&`, a `||` or a `??`.
#[derive(Debug, Clone, Copy)]
pub(super) struct TestBefore {
    value: CompletedMarker,
    at: TextRange,
    op: SyntaxKind,
}

impl TestBefore {
    /// `value`, which was read last, where `op` behind it is one of the three.
    pub(super) fn of(p: &Parser<'_>, value: CompletedMarker, op: SyntaxKind) -> Option<Self> {
        let decides = matches!(
            op,
            SyntaxKind::AMP_AMP | SyntaxKind::PIPE_PIPE | SyntaxKind::QUESTION_QUESTION
        );
        let at = value.span(p).filter(|_| decides)?;
        Some(Self { value, at, op })
    }

    pub(super) const fn at(self) -> TextRange {
        self.at
    }

    /// What holds where the right side runs. `None` where advice can't show all of it.
    pub(super) fn condition(self, p: &Parser<'_>) -> Option<Condition> {
        let text = &p.text()[self.at];
        let is_short = enough_to_show(text).len() == text.len();
        let code = is_short.then(|| whole_in(p, self.at)).flatten()?;
        let kind = self.value.kind(p);
        let in_parens = kind == SyntaxKind::PAREN_EXPR;
        if self.op == SyntaxKind::AMP_AMP {
            return Some(Condition { code, in_parens });
        }
        let operand = if is_operand(kind) {
            code
        } else if self.op == SyntaxKind::PIPE_PIPE
            && kind == SyntaxKind::PREFIX_EXPR
            && let Some(tested) = code.strip_prefix('!')
        {
            // Not `!a` is `a`.
            let code = tested.trim_start().to_owned();
            return Some(Condition {
                code,
                in_parens: false,
            });
        } else {
            format!("({code})")
        };
        let code = if self.op == SyntaxKind::PIPE_PIPE {
            format!("!{operand}")
        } else {
            format!("{operand} == null")
        };
        Some(Condition {
            code,
            in_parens: false,
        })
    }
}

/// What an `if` tests.
#[derive(Debug, Clone)]
pub(super) struct Condition {
    code: String,
    /// All of it stands in one pair of parentheses.
    in_parens: bool,
}

impl Condition {
    /// This and `inner`, which only matters where this holds.
    pub(super) fn and(&self, inner: &Self) -> Self {
        Self {
            code: format!("{} && {}", self.code, inner.code),
            in_parens: false,
        }
    }

    /// Its code between the parentheses that the `if` has.
    pub(super) fn alone(&self) -> &str {
        let inside = self.code.strip_prefix('(').filter(|_| self.in_parens);
        let inside = inside.and_then(|code| code.strip_suffix(')'));
        inside.map_or(&self.code, str::trim)
    }
}
