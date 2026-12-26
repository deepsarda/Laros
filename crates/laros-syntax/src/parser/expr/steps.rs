//! The quick fix of JavaScript's `count++` and `--count`, which are rows of the table of words. Laros has
//! neither, and only a statement assigns (Language specification → Statements → Grammar). So one that's
//! a statement, or all that a lambda does, is `count += 1`. Anywhere else something uses its value, and
//! the assignment has to go on a line of its own, which no edit can choose.

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::parser::expr::misplaced_assign::can_be_assigned;
use crate::parser::{Checkpoint, CompletedMarker, Parser};

/// A `++` or a `--` with what it changes.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser) struct ReadStep {
    sign: TextRange,
    target: TextRange,
}

/// Keeps that the `++` or the `--` at `sign` changes `target`, which was read last. No assignment gives
/// `f()` a value, so that has no quick fix. The advice for a mistake around it has a `…` for both: with one of
/// them left out, the change would be gone without a word.
pub(super) fn note_step(p: &mut Parser<'_>, sign: TextRange, target: CompletedMarker) {
    p.last_step = None;
    let Some(target_at) = target.span(p) else {
        return;
    };
    p.write_gap_in_advice(sign.cover(target_at));
    if can_be_assigned(p, target) {
        p.last_step = Some(ReadStep {
            sign,
            target: target_at,
        });
    }
}

/// Gives the error of a `++` or a `--` that's all of `whole`, read since `from`, its quick fix.
pub(super) fn mend_step(p: &mut Parser<'_>, from: Checkpoint, whole: Option<TextRange>) {
    let is_all = |step: &ReadStep| Some(step.sign.cover(step.target)) == whole;
    let Some(ReadStep { sign, target }) = p.last_step.filter(is_all) else {
        return;
    };
    // Something may follow on its line that the edit would join.
    if !p.at_line_item_end() && !p.at(SyntaxKind::COMMA) {
        return;
    }
    let Some(error) = p.error_since(from, Code::S159, sign) else {
        return;
    };
    let adds = &p.text()[sign] == "++";
    let assigned = if adds { " += 1" } else { " -= 1" }.to_owned();
    let is_before = sign.start() < target.start();
    let between = if is_before {
        TextRange::new(sign.end(), target.start())
    } else {
        TextRange::new(target.end(), sign.start())
    };
    // A comment there stays.
    if !p.text()[between].trim().is_empty() {
        return;
    }
    if is_before {
        let removed = (sign.cover(between), String::new());
        p.give_edit(error, [removed, (TextRange::empty(target.end()), assigned)]);
    } else {
        p.give_edit(error, [(between.cover(sign), assigned)]);
    }
}
