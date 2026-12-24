//! JavaScript's `count++` and `--count` (`S055`). Laros has neither, and only a statement assigns
//! (Language specification → Statements → Grammar). So one that stands alone is `count += 1`, and one
//! whose value is used has to become two lines (Language specification → Lexical structure → Operators
//! and punctuation).
//!
//! What stands around it tells which, so each is told to be a value first, and [a statement](as_all_of)
//! once that's known. Where the other line goes, the [code around it](StepLine) says, and at the end [the
//! whole statement](super::step_lines).
//!
//! **Advice for a mistake around one whose value is used shows a `…` for it.** An `i` in its place would
//! no longer count, and nothing would tell.

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::lexer::refused::{LEFT_OUT, Step, StepLine, StepUse};
use crate::parser::ahead::code_at;
use crate::parser::cursor::ErrorId;
use crate::parser::expr::code_to_write::whole_in;
use crate::parser::expr::misplaced_assign::can_be_assigned;
use crate::parser::expr::test_before::{Condition, TestBefore};
use crate::parser::{CompletedMarker, Parser};

/// What a `++` or a `--` stands beside.
#[derive(Debug, Clone, Copy)]
pub(super) struct Target {
    span: TextRange,
    /// Whether an assignment may give it a value, which none gives `f()`.
    is_assigned: bool,
}

impl Target {
    /// `value`, straight after it was read.
    pub(super) fn of(p: &Parser<'_>, value: CompletedMarker) -> Option<Self> {
        Some(Self {
            span: value.span(p)?,
            is_assigned: can_be_assigned(p, value),
        })
    }
}

/// A `++` or a `--`, consumed last.
#[derive(Debug, Clone, Copy)]
pub(super) struct StepSign {
    op: SyntaxKind,
    at: TextRange,
    /// Where its error stands. `None` in text whose one error is another.
    error: Option<ErrorId>,
}

impl StepSign {
    /// The sign of kind `op` that was consumed last, at `at`.
    pub(super) fn read(p: &Parser<'_>, op: SyntaxKind, at: TextRange) -> Self {
        let error = p.last_error_at(Code::S055, at);
        Self { op, at, error }
    }

    /// Writes its advice out as that of a value, beside `target`, which was read.
    pub(super) fn write_out(self, p: &mut Parser<'_>, target: Target) {
        let whole = self.at.cover(target.span);
        let step = ReadStep {
            sign: self,
            target,
            has_tight_neighbor: has_tight_neighbor(p, whole),
            whole,
            condition: None,
        };
        step.write_as(p, StepUse::Value(p.ctx().step_line()));
        p.write_gap_in_advice(whole);
        p.last_step = Some(step);
    }
}

/// A `++` or a `--` with what it changes.
#[derive(Debug, Clone)]
pub(in crate::parser) struct ReadStep {
    sign: StepSign,
    target: Target,
    /// An operator beside it binds so tight that `i - 1` needs parentheses there.
    has_tight_neighbor: bool,
    /// The code that does nothing else: the tests before it too, in `open && count++`.
    whole: TextRange,
    /// What those tests come to.
    condition: Option<Condition>,
}

impl ReadStep {
    /// What advice shows of what it changes.
    fn target_in(&self, p: &Parser<'_>) -> String {
        let code = self
            .target
            .is_assigned
            .then(|| whole_in(p, self.target.span));
        code.flatten().unwrap_or_else(|| LEFT_OUT.to_owned())
    }

    /// Writes its error's advice out where it `stands`, and gives back what stands there in Laros.
    fn write_as(&self, p: &mut Parser<'_>, stands: StepUse) -> String {
        let target = self.target_in(p);
        let step = Step {
            op: self.sign.op,
            is_before: self.sign.at.start() < self.target.span.start(),
            target: &target,
            test: self.condition.as_ref().map(Condition::alone),
            stands,
            has_tight_neighbor: self.has_tight_neighbor,
        };
        if let Some(error) = self.sign.error {
            let args = step.args(p.quote(self.sign.at));
            p.write_args(error, args);
        }
        step.in_laros()
    }

    /// Whether what it `stands` for does the same there. No code of an `@{ }` changes anything, however it's
    /// written, but a function that an attribute has may. And the arm of a `match` whose value is used needs
    /// a value.
    fn may_stand_as(&self, p: &Parser<'_>, stands: StepUse) -> bool {
        match stands {
            StepUse::Handler => true,
            // Another test beside it isn't whether it's 0.
            StepUse::Test => self.condition.is_none(),
            StepUse::Arm if p.ctx().is_in_arms_of_value() => false,
            _ => p.ctx().step_line() != StepLine::Elsewhere,
        }
    }
}

/// Whether an operator stands beside the code at `step`, which was read last, that would take the `i` of
/// an `i - 1` in its place alone.
fn has_tight_neighbor(p: &mut Parser<'_>, step: TextRange) -> bool {
    let is_tight = |code: &str| code.starts_with(['*', '/', '%']);
    let before = p.text()[..usize::from(step.start())].trim_end();
    let after = code_at(p, step.end().into());
    before.ends_with(['*', '/', '%', '+', '-']) || is_tight(&p.text()[after.start..after.end])
}

/// Writes the advice of a `++` that's all of `whole` as what it `stands` for there, like a statement. All
/// other advice shows what's written there then.
pub(super) fn as_all_of(p: &mut Parser<'_>, whole: Option<TextRange>, stands: StepUse) {
    let is_all = |step: &&ReadStep| Some(step.whole) == whole && step.may_stand_as(p, stands);
    let Some(step) = p.last_step.as_ref().filter(is_all).cloned() else {
        return;
    };
    let laros = step.write_as(p, stands);
    // What a `while` tests is no longer all of it.
    if stands != StepUse::Test {
        p.write_form_in_advice(step.whole, step.sign.at, &laros);
    }
}

/// Keeps that the `++` which is all of `right`, straight after it was read, runs only behind `test`: in a
/// statement the two are an `if`.
pub(super) fn put_behind(p: &mut Parser<'_>, test: TestBefore, right: CompletedMarker) {
    let right = right.span(p);
    let is_all = p
        .last_step
        .as_ref()
        .is_some_and(|step| Some(step.whole) == right);
    if !is_all {
        return;
    }
    let condition = test.condition(p);
    if let (Some(step), Some(condition)) = (p.last_step.as_mut(), condition) {
        step.whole = test.at().cover(step.whole);
        step.condition = Some(match step.condition.take() {
            Some(inner) => condition.and(&inner),
            None => condition,
        });
    }
}

/// [`as_all_of`] for `value`, all that the `@{ }` around it gives: in an `on:` attribute that's a function.
pub(super) fn as_all_of_insertion(p: &mut Parser<'_>, value: Option<TextRange>) {
    let hole = p.nest.last().map(|open| usize::from(open.at.start()));
    let before = hole.map_or("", |hole| &p.text()[..hole]);
    let name = before.strip_suffix('=').unwrap_or_default();
    let name = name.rsplit(|c: char| c.is_whitespace()).next();
    if name.is_some_and(|name| name.starts_with("on:")) {
        as_all_of(p, value, StepUse::Handler);
    }
}
