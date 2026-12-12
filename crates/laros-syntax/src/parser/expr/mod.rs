//! Expression, string literal, lambda, `match`, and pattern parsers.
//!
//! Uses precedence climbing (`docs/design.md:9481-9510, 28421-28439`) with
//! iterative prefix/postfix loops and `stacker::maybe_grow` for deep nesting.

mod atoms;
mod patterns;
mod pratt;
mod record_map;

use crate::parser::{CompletedMarker, Parser};

pub(crate) use self::atoms::{
    parse_arg_list, parse_arg_list_inner, parse_path_expr, parse_string_expr,
};
pub(crate) use self::patterns::{parse_match_arm, parse_match_expr};

/// Parses any expression.
pub(crate) fn parse_expr(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    laros_base::maybe_grow(|| {
        if p.is_lambda_start() {
            Some(atoms::parse_lambda(p))
        } else {
            pratt::parse_expr_bp(p, 0).map(|(m, _)| m)
        }
    })
}
