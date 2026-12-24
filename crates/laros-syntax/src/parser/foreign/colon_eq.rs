//! `:=`, which Go and Python write where Laros has a `=` (`S149`).
//!
//! In Go it declares a name, and in Python it's a value too, so one may stand where Laros holds no
//! such statement. Then the advice says where it goes as well: with a `=` alone it would be refused
//! there again.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::foreign::laros_type::LarosType;
use crate::parser::foreign::pair::Pair;
use crate::parser::foreign::report::{
    edit_as_advised, short_value, short_value_after, what_to_write, written_in,
};
use crate::parser::foreign::stands::{Stands, or_left_out, with_value};
use crate::parser::foreign::type_at::tokens_range;
use crate::parser::foreign::value_type::type_of_value_at;
use crate::parser::{Parser, expr, note};

/// Whether a `:=` stands at lookahead token `n`. No valid code has one after a value.
pub(crate) fn at_colon_eq(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::COLON
        && !p.nth_break_before(n)
        && p.nth(n + 1) == SyntaxKind::EQ
        && p.nth_is_contiguous_with_prev(n + 1)
}

/// Reports the `:=` [at the cursor](at_colon_eq), which stands for `laros`.
pub(crate) fn report_colon_eq(p: &mut Parser<'_>, laros: &str) {
    let operator = tokens_range(p, 0, 2);
    let args = [Arg::Text(":=".into()), expr::write_instead(laros)];
    p.error_with_fix(Code::S149, operator, args, laros);
}

/// Takes the `:` of a `:=` at the cursor, if one stands there after an assignment's target, with its
/// error, and leaves the `=`. One that declares a new name is part of a [`Pair`].
pub(crate) fn refuse_colon_of_assignment(p: &mut Parser<'_>) {
    refuse_colon_of_statement(p, Stands::Freely, None);
}

/// [`refuse_colon_of_assignment`] in a statement that `stands` there, after its `target`.
pub(crate) fn refuse_colon_of_statement(
    p: &mut Parser<'_>,
    stands: Stands,
    target: Option<TextRange>,
) {
    if !at_colon_eq(p, 0) {
        return;
    }
    match stands {
        Stands::Freely => report_colon_eq(p, "="),
        Stands::InAnArm => {
            let target = target
                .map(|target| &p.text()[target])
                .filter(|target| target.len() <= LONGEST_TARGET && !target.contains('\n'))
                .unwrap_or("…");
            let operator = tokens_range(p, 0, 2);
            let value = short_value_after(p, operator.end().into());
            let statement = format!("{target}{}", or_left_out(value));
            let fix = written_in(NoteId::PutInBracesWithEq, statement);
            p.error_at(Code::S149, operator, [Arg::Text(":=".into()), fix]);
        }
        // Markup's code changes no variable, however that's written: the grammar's check reports the
        // whole assignment (`S031`).
        Stands::InAnInsertion => {}
    }
    let colon = p.start();
    p.bump();
    colon.complete(p, SyntaxKind::ERROR);
}

/// The longest target of an assignment that a message writes out, in bytes.
const LONGEST_TARGET: usize = 40;

/// Reports the `:=` of `pair`, whose type in Laros is `ty` and which `example` writes up to its
/// name. Where it can't stand as a declaration, `elsewhere` is what to write instead.
pub(super) fn report_colon_value(
    p: &mut Parser<'_>,
    pair: Pair,
    ty: Option<&LarosType>,
    example: &str,
    elsewhere: Option<Arg>,
) {
    let operator = tokens_range(p, pair.name + 1, pair.name + 3);
    let written = Arg::Text(":=".into());
    if let Some(fix) = elsewhere {
        p.error_at(Code::S149, operator, [written, fix]);
        return;
    }
    let fix = if ty.is_some() || type_of_value_at(p, pair.name + 3).is_told {
        let declaration = with_value(p, pair, example);
        what_to_write(ty, declaration)
    } else {
        let value = short_value(p, pair);
        let example = Arg::Text(format!("{example}{value}").into());
        Arg::Note(NoteId::WriteOneLike, [note(NoteId::AType), example].into())
    };
    // With a `=` alone it's right only with a type and a value that are written as in Laros.
    let is_told = ty.is_some_and(|ty| !ty.changed) && !example.contains(" = ");
    let args = [written, fix];
    let edit = if is_told {
        edit_as_advised(p, pair, operator, "=")
    } else {
        None
    };
    match edit {
        Some((replaced, text)) => {
            p.error_with_wider_fix(Code::S149, operator, args, replaced, text)
        }
        None => p.error_at(Code::S149, operator, args),
    }
}
