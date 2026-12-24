//! JavaScript's `count++` and `--count`, as the advice around them writes them: `count += 1`. Laros has
//! neither, and only a statement assigns (Language specification → Statements → Grammar), so one that
//! stands in a value, as in `a[i++] = 1`, has no such form.

use laros_base::TextRange;
use laros_diagnostics::enough_to_show;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::expr::code_to_write::shown_on_its_line;

/// What the statement being read is so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    /// Nothing: its first token comes next.
    Start,
    /// A name, with members and indexes after it, inside that many of its brackets.
    Name { brackets: usize },
    /// Something that no value can be given to.
    Other,
}

impl Target {
    /// Goes on past a token of `kind`, after one of kind `before`.
    fn pass(self, kind: SyntaxKind, before: SyntaxKind) -> Self {
        match (self, kind) {
            (Self::Start, SyntaxKind::NAME) => Self::Name { brackets: 0 },
            (Self::Name { brackets }, SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET) => {
                let brackets = brackets + 1;
                Self::Name { brackets }
            }
            (Self::Name { brackets: 0 }, kind) => {
                if kind == SyntaxKind::DOT || before == SyntaxKind::DOT {
                    self
                } else {
                    Self::Other
                }
            }
            (Self::Name { brackets }, SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET) => {
                let brackets = brackets - 1;
                Self::Name { brackets }
            }
            (Self::Name { .. }, _) => self,
            (Self::Start | Self::Other, _) => Self::Other,
        }
    }
}

/// The code in `span`, a block, on one line and with `n += 1` for each `n++` and `++n` in it. `None`
/// where one of them is no statement, or the block is too long to show.
pub(super) fn with_ones_added(p: &Parser<'_>, span: TextRange) -> Option<String> {
    let start = usize::from(span.start());
    let end = start + enough_to_show(&p.text()[span]).len();
    let mut code = String::with_capacity(end - start);
    let mut copied = start;
    let mut target = Target::Start;
    // The operator read before its target, and whether one was read after it.
    let (mut step_before, mut is_stepped) = (None, false);
    let mut before = SyntaxKind::SEMI;
    let mut before_end = start;
    loop {
        let token = code_at(p, before_end);
        if token.start >= end || token.kind == SyntaxKind::EOF {
            code.push_str(p.text().get(copied..end)?);
            return shown_on_its_line(&code);
        }
        let is_edge = matches!(
            token.kind,
            SyntaxKind::L_BRACE | SyntaxKind::R_BRACE | SyntaxKind::SEMI
        );
        if is_edge || is_stepped || token.starts_another(before) {
            if let Some(sign) = step_before.take() {
                if target != (Target::Name { brackets: 0 }) {
                    return None;
                }
                code.push_str(&p.text()[copied..before_end]);
                code.push_str(sign);
                copied = before_end;
                is_stepped = true;
            }
            // Something else of the statement stands behind the operator.
            let goes_on = token.kind == SyntaxKind::L_BRACE || !(is_edge || token.break_before);
            if is_stepped && goes_on {
                return None;
            }
            is_stepped = false;
            target = Target::Start;
        }
        let sign = match token.kind {
            SyntaxKind::REFUSED_PLUS_PLUS => Some(" += 1"),
            SyntaxKind::REFUSED_MINUS_MINUS => Some(" -= 1"),
            _ => None,
        };
        if let Some(sign) = sign {
            match target {
                Target::Start if step_before.is_none() => {
                    code.push_str(&p.text()[copied..token.start]);
                    copied = code_at(p, token.end).start;
                    step_before = Some(sign);
                }
                Target::Name { brackets: 0 } if step_before.is_none() => {
                    code.push_str(&p.text()[copied..before_end]);
                    code.push_str(sign);
                    copied = token.end;
                    is_stepped = true;
                }
                _ => return None,
            }
        } else if !is_edge {
            target = target.pass(token.kind, before);
        }
        before = token.kind;
        before_end = token.end;
    }
}
