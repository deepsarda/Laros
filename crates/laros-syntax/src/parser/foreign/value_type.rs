//! The type of a declaration that has none written, or one of any value, as far as [its value
//! shows](crate::parser::parts::type_to_write) that: for a message that writes out what's meant.

use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::laros_type::LarosType;
use crate::parser::foreign::type_at::TypeAt;
use crate::parser::parts::{ValueType, type_shown_by};

/// The first token of the value at lookahead token `n`, a string as one.
fn value_at(p: &mut Parser<'_>, n: usize) -> Ahead {
    let start = p.nth_offset(n);
    code_at(p, start)
}

/// `laros`, the type `ty` of a declaration in Laros, whose value starts at lookahead token `value`.
/// For a type of any value it's the one that the value shows, or has a `…` where that doesn't tell.
/// With no value it stays an example.
pub(super) fn told_by_value(
    p: &mut Parser<'_>,
    ty: TypeAt,
    laros: LarosType,
    value: Option<usize>,
) -> LarosType {
    let Some(value) = value.filter(|_| laros.is_told_by_value()) else {
        return laros;
    };
    let first = value_at(p, value);
    match type_shown_by(p, first) {
        Some(ValueType::Is(shown)) => laros.meant_as(shown),
        Some(ValueType::Null) => ty.in_laros_leaving_any_out(p).allowing_null(),
        Some(ValueType::List | ValueType::Assigns) | None => ty.in_laros_leaving_any_out(p),
    }
}
