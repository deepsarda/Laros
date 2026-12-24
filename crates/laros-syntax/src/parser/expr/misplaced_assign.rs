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
use crate::name_case::right_name;
use crate::parser::expr::assign_ops::{
    AssignOp, Operation, at_assign_op, take_assign_op, worked_out,
};
use crate::parser::expr::code_to_write::{LEFT_OUT, part_in, quote_code};
use crate::parser::expr::new_map::IndexedEntry;
use crate::parser::expr::operators::COMPARISON;
use crate::parser::expr::pratt::{ReadExpr, binary, parse_expr_bp};
use crate::parser::expr::{
    at_line_of_its_own, expect_after, expect_expr_after, missing_value_after, read_expr, read_value,
};
use crate::parser::foreign::at_colon_eq;
use crate::parser::parts::type_to_write_for;
use crate::parser::{CompletedMarker, Parser, note};

/// What takes a `:` and a value after its name or its key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Named {
    Argument,
    /// A field of a record, whose name stands before its braces.
    Field,
    /// A field of an object that a `new` makes, as in C#, where its name starts uppercase.
    FieldOfNew,
    /// A field in braces with no record's name before them, `{ n = 1 }`. In Kotlin and Swift that's a
    /// function which assigns.
    FieldInBraces,
    /// An entry of a map, whose braces may be such a function's too.
    MapEntry,
}

impl Named {
    /// What `written` is called in Laros, for a message about the `=` after it. **Only C#'s `=` tells
    /// that its capital is C#'s too**: with a `:`, a field is named as its record has it, which may be a
    /// package's.
    fn name_in_laros(self, written: &str) -> Option<String> {
        let is_renamed = self == Self::FieldOfNew;
        is_renamed.then(|| right_name(written, false)).flatten()
    }

    /// Whether nothing but a `:` can be meant by a `=` between `name` and the value above the cursor, so
    /// that `laros fix` may write it. **Where an assignment can, it would be gone without a word.** A `,`
    /// between two entries tells that they're no statements, and so does a key that no language assigns
    /// to.
    fn takes_only_a_colon(self, p: &mut Parser<'_>, name: CompletedMarker) -> bool {
        match self {
            Self::Argument => false,
            Self::Field | Self::FieldOfNew => true,
            Self::MapEntry if is_constant(name.kind(p)) => true,
            Self::FieldInBraces | Self::MapEntry => {
                let name = name.span(p);
                name.is_some_and(|name| is_beside_a_comma(p, name))
            }
        }
    }
}

/// Whether a `,` stands before or behind the entry that starts at `first` and goes on up to the cursor, with
/// another entry beyond it.
fn is_beside_a_comma(p: &mut Parser<'_>, first: TextRange) -> bool {
    let has_next =
        p.at(SyntaxKind::COMMA) && !matches!(p.nth(1), SyntaxKind::R_BRACE | SyntaxKind::EOF);
    has_next || p.is_after_comma(first)
}

/// What a misplaced `=` stands for.
#[derive(Debug, Clone, Copy)]
enum Meant<'a> {
    Comparison,
    Colon {
        named: Named,
        /// [Nothing else](Named::takes_only_a_colon) can be meant.
        is_sure: bool,
    },
    /// An assignment by this operator, whose value is wanted here.
    Assignment(&'a str),
    /// What a `+=` or its kin works out, after what can't be given a value.
    Value(Operation),
    /// The declaration of a name, by `:=`, whose value is wanted here, with the type to write for it.
    Declaration {
        ty: &'a str,
        /// Whether that's all of its type, and the value is a literal to copy.
        is_exact: bool,
    },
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
        let op = if at_colon_assign(p) {
            take_colon_eq(p)
        } else {
            take_assign_op(p)
        };
        let right = expect_after(p, op.text, read_value);
        // In `x = y := 1` the declaration has the error.
        let value = right.filter(|right| !right.declares);
        let value = value.map(|value| value.whole);
        let worked_out = op.operation().filter(|_| !assigns);
        meant = match worked_out {
            _ if compares => Meant::Comparison,
            Some(operation) => Meant::Value(operation),
            // A `:=` stands for a `=`.
            None => Meant::Assignment(if op.text == ":=" { "=" } else { op.text }),
        };
        // Another language's operator, like `??=`, is an error of its own.
        misplaced = if op.is_refused {
            refuse_operator(p, op, assigns, left, value);
            None
        } else {
            op.range.zip(left.zip(value))
        };
        whole = assignment.complete(p, SyntaxKind::BIN_EXPR);
        target = right.and_then(ReadExpr::before_assignment);
    }
    if let Some((op, sides)) = misplaced {
        report(p, meant, op, sides);
    }
    whole
}

/// Takes the `:=` at the cursor.
fn take_colon_eq(p: &mut Parser<'_>) -> AssignOp<'static> {
    let before = p.checkpoint();
    p.bump_joined(SyntaxKind::REFUSED_ASSIGN, 2);
    AssignOp::colon_eq(p.span_since(before))
}

/// Reports `op`, an operator that Laros has none of, between `left` and `right`. Where `left` can be
/// given a value, as `assigns` says, the assignment has to stand alone. After anything else the advice
/// is only what the operator works out.
fn refuse_operator(
    p: &mut Parser<'_>,
    op: AssignOp<'_>,
    assigns: bool,
    left: Option<TextRange>,
    right: Option<CompletedMarker>,
) {
    let Some(at) = op.range else {
        return;
    };
    let advice = if let Some(operation) = op.operation() {
        let left = left.map_or_else(|| LEFT_OUT.to_owned(), |left| part_in(p, left));
        let value = Arg::Text(worked_out(p, operation, &left, right).code.into());
        if assigns {
            let parts = [Arg::Text(left.into()), Arg::Text("=".into()), value];
            Arg::Note(NoteId::AssignAbove, parts.into())
        } else {
            Arg::Note(NoteId::WriteTheCode, [value].into())
        }
    } else {
        note(NoteId::CompareOrAssign)
    };
    p.error_at(Code::S149, at, [p.quote(at), advice]);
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
    let read = expect_after(p, ":=", read_expr);
    if let (Some(op), Some(read)) = (op, read)
        && !read.declares
        && !at_misplaced(p)
        && let Some(value) = read.whole.span(p)
    {
        let ty = type_to_write_for(p, value);
        let declaration = Meant::Declaration {
            ty: &ty.text,
            is_exact: ty.is_told && is_literal(read.whole.kind(p)),
        };
        report(p, declaration, op, (name, read.whole));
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

/// Whether a node of `kind` is a literal, or one after an operator: `1`, `-1`, `"a"` and `[1, 2]`, but
/// not `1 == a`. So is `!a`, whatever `a` is.
const fn is_literal(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::LITERAL_EXPR
            | SyntaxKind::STRING_EXPR
            | SyntaxKind::LIST_EXPR
            | SyntaxKind::PREFIX_EXPR
    )
}

/// Whether a node of `kind` is a value that no language assigns to: `1`, `-1` and `"a"`.
const fn is_constant(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::LITERAL_EXPR | SyntaxKind::STRING_EXPR | SyntaxKind::PREFIX_EXPR
    )
}

/// Whether an assignment may give `target` a value: a variable, or a member or an item of one, as
/// `a.b[0]` is. None can step through a value that may be missing, as `a?.b` does (Language
/// specification → Statements → Assignment, rule 6).
pub(super) fn can_be_assigned(p: &Parser<'_>, target: CompletedMarker) -> bool {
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
    if let (Some(left), Some(right), false) = (left_side, right, reported)
        && !right.declares
    {
        report(p, Meant::Comparison, op, (left, right.whole));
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
    if !colon_and_eq && !p.at(SyntaxKind::EQ) {
        // The name of an argument or a field may be a variable's too.
        let assigns = named != Named::MapEntry || name.is_some_and(|key| can_be_assigned(p, key));
        let wrong = p.start();
        let op = take_assign_op(p);
        wrong.complete(p, SyntaxKind::ERROR);
        let right = expect_expr_after(p, op.text);
        report_operator(p, op, assigns, left, right);
        return;
    }
    let before = p.checkpoint();
    let written = if colon_and_eq {
        p.bump(); // `:`
        let wrong = p.start();
        p.bump(); // `=`
        wrong.complete(p, SyntaxKind::ERROR);
        ":="
    } else {
        p.bump_remap(Some(SyntaxKind::COLON));
        "="
    };
    let op = p.span_since(before);
    let sides = left.zip(expect_expr_after(p, written));
    if let Some((op, sides)) = op.zip(sides) {
        let is_sure = name.is_some_and(|name| named.takes_only_a_colon(p, name));
        report(p, Meant::Colon { named, is_sure }, op, sides);
    }
}

/// Reports `op`, an operator like `+=`, between `left` and `right`. `assigns` is whether the left one can
/// be given a value.
fn report_operator(
    p: &mut Parser<'_>,
    op: AssignOp<'_>,
    assigns: bool,
    left: Option<TextRange>,
    right: Option<CompletedMarker>,
) {
    if op.is_refused {
        refuse_operator(p, op, assigns, left, right);
    } else if let Some((at, sides)) = op.range.zip(left.zip(right)) {
        let worked_out = op.operation().filter(|_| !assigns);
        let meant = worked_out.map_or(Meant::Assignment(op.text), Meant::Value);
        report(p, meant, at, sides);
    }
}

/// Reports the operator `op` between the two `sides`.
fn report(
    p: &mut Parser<'_>,
    meant: Meant<'_>,
    op: TextRange,
    sides: (TextRange, CompletedMarker),
) {
    let Some(right) = sides.1.span(p) else {
        return;
    };
    let renamed = match meant {
        Meant::Colon { named, .. } => named.name_in_laros(&p.text()[sides.0]),
        _ => None,
    };
    let [mut left, right] = [sides.0, right].map(|side| quote_code(p, side));
    if let Some(name) = &renamed {
        left = Arg::Text(name.as_str().into());
    }
    let (text, fix) = match meant {
        Meant::Comparison => (
            NoteId::AssignmentComparesNothing,
            Arg::Note(NoteId::WriteAComparison, [left, right].into()),
        ),
        Meant::Colon { named, .. } => {
            let text = match named {
                Named::Argument => NoteId::ArgumentTakesAColon,
                Named::Field | Named::FieldOfNew | Named::FieldInBraces => NoteId::FieldTakesAColon,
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
        Meant::Value(operation) => {
            let left = part_in(p, sides.0);
            let value = Arg::Text(worked_out(p, operation, &left, Some(sides.1)).code.into());
            let fix = Arg::Note(NoteId::WriteTheCode, [value].into());
            (NoteId::AssignmentHasNoValue, fix)
        }
        Meant::Declaration { ty, is_exact } => {
            let ty = Arg::Text(ty.into());
            let fix = if is_exact {
                Arg::Note(NoteId::DeclareAbove, [ty, left, right].into())
            } else {
                Arg::Note(NoteId::DeclareAboveWithType, [ty, left].into())
            };
            (NoteId::AssignmentHasNoValue, fix)
        }
    };
    let args = [note(text), fix];
    if let Meant::Colon { is_sure: true, .. } = meant {
        let name = renamed.map(|name| (sides.0, name));
        let colon = (op, ":".to_owned());
        p.error_with_changes(Code::S173, op, args, name.into_iter().chain([colon]));
    } else {
        p.error_at(Code::S173, op, args);
    }
}

/// Reports the `=` of `entry`, C#'s `["a"] = 1`: its key stands in Laros without the `[ ]`, `"a": 1`. The edit
/// removes them, on [the same terms](Named::takes_only_a_colon) as it writes the `:`.
pub(super) fn report_indexed_entry(p: &mut Parser<'_>, entry: &IndexedEntry) {
    let Some(value) = entry.value.span(p) else {
        return;
    };
    let sides = [entry.key.at, value].map(|side| quote_code(p, side));
    let args = [
        note(NoteId::MapEntryTakesAColon),
        Arg::Note(NoteId::WriteAColon, sides.into()),
    ];
    let [open, close] = entry.brackets;
    if is_constant(entry.key.node.kind(p)) || is_beside_a_comma(p, open) {
        let changes = [(open, ""), (close, ""), (entry.sign, ":")];
        let changes = changes.map(|(at, text)| (at, text.to_owned()));
        p.error_with_changes(Code::S173, entry.sign, args, changes);
    } else {
        p.error_at(Code::S173, entry.sign, args);
    }
}
