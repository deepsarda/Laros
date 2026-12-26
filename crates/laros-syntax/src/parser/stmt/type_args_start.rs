//! A type's name and `<` where a statement starts: type arguments or less-than (Language
//! specification → Markup → Modes → Where a tag can start, rule 2).

use crate::SyntaxKind;
use crate::name_case::starts_uppercase;
use crate::parser::Parser;

/// `Upper<` at a statement's start opens type arguments (Compiler → 10. The front end → The
/// parser → Where the grammar alone can't choose). A record literal (`Box<number> { … }`) and a
/// call (`make<Todo>(…)`) start with type arguments too, so they stay expressions.
pub(crate) fn is_upper_type_args_stmt_start(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return false;
    }
    if !starts_uppercase(p.current_text()) || p.nth(1) != SyntaxKind::LT || p.nth_break_before(1) {
        return false;
    }
    // A closing tag, which no type starts with.
    if p.nth(2) == SyntaxKind::SLASH && p.nth_is_contiguous_with_prev(2) {
        return false;
    }
    if let Some(after_ty) = p.scan_type_lookahead(0)
        && matches!(p.nth(after_ty), SyntaxKind::L_BRACE | SyntaxKind::L_PAREN)
        && !p.nth_break_before(after_ty)
    {
        return false;
    }
    true
}
