//! A type's name and `<` where a statement starts: type arguments or less-than (Language
//! specification → Markup → Modes → Where a tag can start, rule 2).

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::parser::ahead::CodeTokens;
use crate::parser::tag_starts::TagStarts;
use crate::parser::{CodeFrom, Parser};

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

/// Whether each `name<` that a scan read starts a constant, by where its name stands.
#[derive(Debug, Default)]
pub(in crate::parser) struct ConstantScans(BTreeMap<CodeFrom, bool>);

/// Whether the `Upper<` at the cursor starts a constant of an `@{ }`. Its value is used, so there
/// `High < b` compares, and `<` opens type arguments only where a type and then a name follow
/// (Language specification → Markup → Modes → Where a tag can start, rule 2).
///
/// The `=` after that name tells, since no comparison has one outside its brackets and its tags.
/// So what's wrong with the type, as in `Set<"a" | "b"> all = c`, or with the name, as in
/// `List<Todo> _ = b`, is still the declaration's one mistake.
pub(super) fn declares_with_type_args(p: &mut Parser<'_>) -> bool {
    let name = p.current_token_start();
    let from = p.code_from(name);
    if !p.constant_scans.0.contains_key(&from) {
        scan(p, name);
    }
    p.constant_scans.0.get(&from).copied().unwrap_or(false)
}

/// Reads on from the `name<` at byte `name` to what tells whether it starts a constant, and keeps
/// what it finds for each other one it meets: a statement on the same line asks again, so in
/// `A< A< A<…` each would read all the rest.
fn scan(p: &mut Parser<'_>, name: usize) {
    let mut code = CodeTokens::from(name);
    let mut last = code.next(p);
    let mut tags = TagStarts::after(last.kind);
    // The names nothing has told of yet: those outside the brackets read, then those in each.
    let mut waiting = vec![vec![name]];
    while let Some(names) = waiting.last_mut() {
        let token = code.next(p);
        let before = CodeTokens::last_kind(last.kind);
        if token.starts_another(before) {
            keep(p, names, false);
        }
        match token.kind {
            // `>=` is a `>` and an `=` that touch.
            SyntaxKind::EQ => {
                keep(
                    p,
                    names,
                    last.kind != SyntaxKind::GT || last.end < token.start,
                );
            }
            SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::DOLLAR_L_BRACE => waiting.push(Vec::new()),
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                keep(p, names, false);
                waiting.pop();
            }
            SyntaxKind::LT if !tags.starts_tag(p, token.end) => {
                if last.kind == SyntaxKind::NAME {
                    names.push(last.start);
                }
            }
            // An insertion in this one asks about its own code, so none is read twice.
            SyntaxKind::LT | SyntaxKind::AT_BRACE | SyntaxKind::SEMI | SyntaxKind::EOF => {
                for mut names in waiting {
                    keep(p, &mut names, false);
                }
                return;
            }
            _ => {}
        }
        if p.constant_scans.0.contains_key(&p.code_from(name)) {
            return;
        }
        tags.pass(CodeTokens::last_kind(token.kind));
        last = token;
    }
}

/// Keeps `starts` of each of `names`, which wait no more.
fn keep(p: &mut Parser<'_>, names: &mut Vec<usize>, starts: bool) {
    for name in names.drain(..) {
        let name = p.code_from(name);
        p.constant_scans.0.insert(name, starts);
    }
}
