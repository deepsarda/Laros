//! A `=` or a `+=` after a value, where no assignment can stand (`S173`). An assignment is a
//! statement, so it's never a value (Language specification → Expressions → Precedence, rule 2).
//!
//! What was meant depends on where it stands: `==` in a condition, a `:` after the name of an
//! argument or a field and after a map's key, and an assignment of its own anywhere else. Where
//! Laros has a token for what was meant, the tree holds that one, so both sides read as they would
//! in the right text. A `:=` of Go and Python stands for a `=` in all of these places, but after a
//! name alone it [declares that name](parse_declared).

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::expr::foreign_ops::{at_assign_op, bump_assign_op};
use crate::parser::expr::pratt::{COMPARISON, ReadExpr, binary, parse_expr_bp};
use crate::parser::expr::{
    at_line_of_its_own, expect_after, expect_expr_after, missing_value_after, read_expr, read_value,
};
use crate::parser::foreign::{at_colon_eq, type_of_value_at};
use crate::parser::{CompletedMarker, Parser, note};

/// What takes a `:` and a value after its name or its key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Named {
    Argument,
    Field,
    MapEntry,
}

/// What a misplaced `=` stands for.
#[derive(Debug, Clone, Copy)]
enum Meant<'a> {
    Comparison,
    Colon(Named),
    /// An assignment by this operator, whose value is wanted here.
    Assignment(&'a str),
    /// The declaration of a name, by `:=`, whose value is wanted here, with its type where the value
    /// is a literal.
    Declaration(Option<&'static str>),
}

/// The assignments after `value`, a whole expression, each an operand of the next: `y = z = 1`. The
/// last one is the one error, since it's the first to write above. Gives back all of it as one
/// value, or `value` itself when no assignment follows.
pub(super) fn refuse_assignments(p: &mut Parser<'_>, value: ReadExpr) -> CompletedMarker {
    let ReadExpr {
        mut whole,
        last: mut target,
        ..
    } = value;
    let mut misplaced = None;
    let mut meant = Meant::Comparison;
    while at_misplaced(p) {
        let assigns = target.is_some_and(|target| can_be_assigned(p, target));
        // `1 = a` gives nothing a value, so there `==` was meant. With a mistake in the left side
        // too, as in `if = a`, nothing tells what was.
        let known = target.filter(|target| assigns || !target.has_mistake(p));
        let left = known.and_then(|target| target.span(p));
        let compares = !assigns && (p.at(SyntaxKind::EQ) || at_colon_assign(p));
        let assignment = whole.precede(p);
        let before = p.checkpoint();
        let written = if at_colon_assign(p) {
            p.bump_joined(SyntaxKind::REFUSED_ASSIGN, 2);
            "="
        } else {
            bump_assign_op(p)
        };
        // Another language's operator, like `??=`, has its error there.
        let op = p.span_since(before).filter(|_| p.clean_since(before));
        let right = expect_after(p, written, read_value);
        let right_side = right.and_then(|right| right.whole.span(p));
        // In `x = y := 1` the declaration has the error.
        let declares = right.is_some_and(|right| right.declares);
        misplaced = op.zip(left).zip(right_side).filter(|_| !declares);
        meant = if compares {
            Meant::Comparison
        } else {
            Meant::Assignment(written)
        };
        whole = assignment.complete(p, SyntaxKind::BIN_EXPR);
        target = right.and_then(ReadExpr::before_assignment);
    }
    if let Some(((op, left), right)) = misplaced {
        report(p, meant, op, [left, right]);
    }
    whole
}

/// Whether a name with a `:=` after it stands at the cursor, where a value is wanted: in Go and
/// Python that declares the name.
pub(super) fn at_declared(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME) && at_colon_eq(p, 1)
}

/// The declaration [at the cursor](at_declared), through its value, which goes on as far as an
/// expression can. In `y := z := 1` each one's value is the next.
///
/// It's a binary node with the name in an error node, as a `NAME_DEF`: so the name counts as
/// declared, and the value's own mistakes still show. The last one is the one error, in
/// `y := a && z := 1` too, unless a `=` comes after it, which [has it](refuse_assignments).
pub(super) fn parse_declared(p: &mut Parser<'_>) -> ReadExpr {
    let mut opened = Vec::new();
    let (name, op) = loop {
        opened.push(p.start());
        let name = p.current_range();
        bump_declared_name(p);
        let before = p.checkpoint();
        p.bump_joined(SyntaxKind::REFUSED_ASSIGN, 2);
        if at_line_of_its_own(p) || !at_declared(p) {
            break (name, p.span_since(before));
        }
    };
    let ty = type_of_value_at(p, 0);
    let read = expect_after(p, "=", read_expr);
    let span = read.and_then(|read| read.whole.span(p));
    if let (Some(op), Some(read), Some(value)) = (op, read, span)
        && !read.declares
        && !at_misplaced(p)
    {
        let ty = ty.filter(|_| is_literal(read.whole.kind(p)));
        report(p, Meant::Declaration(ty), op, [name, value]);
    }
    let innermost = opened.pop().expect("the first declaration was opened");
    let mut whole = innermost.complete(p, SyntaxKind::BIN_EXPR);
    while let Some(outer) = opened.pop() {
        whole = outer.complete(p, SyntaxKind::BIN_EXPR);
    }
    ReadExpr::declaration(whole, read)
}

/// Takes the name at the cursor, which no place in a value declares.
fn bump_declared_name(p: &mut Parser<'_>) {
    let refused = p.start();
    let name = p.start();
    p.bump();
    name.complete(p, SyntaxKind::NAME_DEF);
    refused.complete(p, SyntaxKind::ERROR);
}

/// Whether a `=`, a `+=` or a `:=` goes on with the value above the cursor.
fn at_misplaced(p: &mut Parser<'_>) -> bool {
    (at_assign_op(p, 0) || at_colon_assign(p)) && !p.statement_ends_at_line_break(false)
}

/// Whether a `:=` stands at the cursor. No valid code has one after a value.
fn at_colon_assign(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::COLON) && p.nth(1) == SyntaxKind::EQ && p.nth_is_contiguous_with_prev(1)
}

/// Whether a node of `kind` is a literal, so its first token tells its type: `1`, `-1`, `"a"` and
/// `[1, 2]`, but not `1 == a`. So is `!a`, whatever `a` is.
const fn is_literal(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::LITERAL_EXPR
            | SyntaxKind::STRING_EXPR
            | SyntaxKind::LIST_EXPR
            | SyntaxKind::PREFIX_EXPR
    )
}

/// Whether an assignment may give `target` a value: a variable, or a member or an item of one, as
/// `a.b[0]` is. None can step through a value that may be missing, as `a?.b` does (Language
/// specification → Statements → Assignment, rule 6).
fn can_be_assigned(p: &Parser<'_>, target: CompletedMarker) -> bool {
    target.is_chain_of(p, |kind, own_token| match kind {
        SyntaxKind::PATH_EXPR | SyntaxKind::INDEX_EXPR => true,
        SyntaxKind::FIELD_EXPR => own_token == SyntaxKind::DOT,
        _ => false,
    })
}

/// The `=` at the cursor and its right side, after `left`, in a condition: read as the `==` that
/// was meant. `reported` says whether the condition has this error already, as in `a = b = c`.
pub(super) fn parse_as_comparison(p: &mut Parser<'_>, left: ReadExpr, reported: bool) -> ReadExpr {
    // In `a && = 1` the missing value is the error.
    let left_side = left.last.and_then(|_| left.whole.span(p));
    let comparison = left.whole.precede(p);
    let op = p.current_range();
    p.bump_remap(Some(SyntaxKind::EQ_EQ));
    let right = parse_expr_bp(p, COMPARISON);
    if right.is_none() {
        missing_value_after(p, "=");
    }
    let right_side = right.and_then(|right| right.whole.span(p));
    let declares = right.is_some_and(|right| right.declares);
    if let (Some(left), Some(right), false) = (left_side, right_side, reported || declares) {
        report(p, Meant::Comparison, op, [left, right]);
    }
    binary(comparison.complete(p, SyntaxKind::BIN_EXPR), right, None)
}

/// The `:` and the value after `name`, which names one of `named`. A `=` in place of the `:`, or
/// after it, is one error.
pub(super) fn parse_named_value(p: &mut Parser<'_>, name: Option<CompletedMarker>, named: Named) {
    let colon_and_eq =
        p.at(SyntaxKind::COLON) && p.nth(1) == SyntaxKind::EQ && !p.nth_break_before(1);
    if !colon_and_eq && !at_assign_op(p, 0) {
        if p.expect(SyntaxKind::COLON, ":") {
            let _ = expect_expr_after(p, ":");
        }
        return;
    }
    let left = name.and_then(|name| name.span(p));
    let before = p.checkpoint();
    let (meant, written) = if colon_and_eq {
        p.bump(); // `:`
        let wrong = p.start();
        p.bump(); // `=`
        wrong.complete(p, SyntaxKind::ERROR);
        (Meant::Colon(named), ":=")
    } else if p.at(SyntaxKind::EQ) {
        p.bump_remap(Some(SyntaxKind::COLON));
        (Meant::Colon(named), "=")
    } else {
        let wrong = p.start();
        let written = bump_assign_op(p);
        wrong.complete(p, SyntaxKind::ERROR);
        (Meant::Assignment(written), written)
    };
    let op = p.span_since(before).filter(|_| p.clean_since(before));
    let right = expect_expr_after(p, written).and_then(|right| right.span(p));
    if let (Some(op), Some(left), Some(right)) = (op, left, right) {
        report(p, meant, op, [left, right]);
    }
}

/// Reports the operator `op` between the two `sides`.
fn report(p: &mut Parser<'_>, meant: Meant<'_>, op: TextRange, sides: [TextRange; 2]) {
    let [left, right] = sides.map(|side| p.quote(side));
    let (text, fix) = match meant {
        Meant::Comparison => (
            NoteId::AssignmentComparesNothing,
            Arg::Note(NoteId::WriteAComparison, [left, right].into()),
        ),
        Meant::Colon(named) => {
            let text = match named {
                Named::Argument => NoteId::ArgumentTakesAColon,
                Named::Field => NoteId::FieldTakesAColon,
                Named::MapEntry => NoteId::MapEntryTakesAColon,
            };
            (text, Arg::Note(NoteId::WriteAColon, [left, right].into()))
        }
        Meant::Assignment(written) => {
            let written = Arg::Text(written.into());
            (
                NoteId::AssignmentHasNoValue,
                Arg::Note(NoteId::AssignAbove, [left, written, right].into()),
            )
        }
        Meant::Declaration(ty) => {
            let fix = match ty {
                Some(ty) => Arg::Note(
                    NoteId::DeclareAbove,
                    [Arg::Text(ty.into()), left, right].into(),
                ),
                None => Arg::Note(NoteId::DeclareAboveWithType, [left].into()),
            };
            (NoteId::AssignmentHasNoValue, fix)
        }
    };
    let args = [note(text), fix];
    // In a field and an entry nothing else can be meant. An argument may be an assignment.
    if matches!(meant, Meant::Colon(Named::Field | Named::MapEntry)) {
        p.error_with_fix(Code::S173, op, args, ":");
    } else {
        p.error_at(Code::S173, op, args);
    }
}
