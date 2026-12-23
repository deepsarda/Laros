//! A type's name and `<` where a statement starts: type arguments or less-than (Language
//! specification → Markup → Modes → Where a tag can start, rule 2).

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{CodeTokens, starts_tag};

/// `Upper<` at a statement's start opens type arguments (Compiler → 10. The front end → The
/// parser → Where the grammar alone can't choose). A record literal (`Box<number> { … }`) and a
/// call (`make<Todo>(…)`) start with type arguments too, so they stay expressions.
pub(crate) fn is_upper_type_args_stmt_start(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return false;
    }
    let is_upper = p
        .current_text()
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_uppercase);
    if !is_upper || p.nth(1) != SyntaxKind::LT || p.nth_break_before(1) {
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

/// Whether the `Upper<` at the cursor starts a constant of an `@{ }`. Its value is used, so there
/// `High < b` compares, and `<` opens type arguments only where a type and then a name follow
/// (Language specification → Markup → Modes → Where a tag can start, rule 2).
///
/// The `=` after that name tells, since no comparison has one outside its brackets and its tags.
/// So what's wrong with the type, as in `Set<"a" | "b"> all = c`, or with the name, as in
/// `List<Todo> _ = b`, is still the declaration's one mistake.
pub(super) fn declares_with_type_args(p: &Parser<'_>) -> bool {
    let mut code = CodeTokens::from(p.offset());
    let mut last = code.next(p);
    let mut depth = 0usize;
    loop {
        let token = code.next(p);
        let before = CodeTokens::last_kind(last.kind);
        if depth == 0 && token.starts_another(before) {
            return false;
        }
        match token.kind {
            // `>=` is a `>` and an `=` that touch.
            SyntaxKind::EQ if depth == 0 => {
                return last.kind != SyntaxKind::GT || last.end < token.start;
            }
            SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::DOLLAR_L_BRACE => depth += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE if depth > 0 => {
                depth -= 1;
            }
            SyntaxKind::LT if starts_tag(p, before, token.end) => return false,
            // An insertion in this one asks about its own code, so none is read twice.
            SyntaxKind::AT_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::R_BRACE
            | SyntaxKind::SEMI
            | SyntaxKind::EOF => return false,
            _ => {}
        }
        last = token;
    }
}
