//! A declaration where none of its kind can stand, like a `record` in an `impl`: the error node
//! around it still says which names it declares, so what uses one is known to use a name whose
//! declaration is broken, and gives no error of its own.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::dispatch::{self, DeclWord};
use crate::parser::decls::parse_name_def;
use crate::parser::decls::strings::at_string;
use crate::parser::foreign::type_at;
use crate::parser::type_scan::TypeNames;

/// Takes the declaration at the cursor through the name it declares, or an import's names, each a
/// `NAME_DEF` straight in the error node around. Takes nothing where none stands.
pub(crate) fn bump_through_names(p: &mut Parser<'_>) {
    while matches!(p.current(), SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE) {
        p.bump();
    }
    if p.at(SyntaxKind::KW_IMPORT) {
        bump_through_import(p);
        return;
    }
    if let Some(name) = declared_name(p) {
        for _ in 0..name {
            p.bump();
        }
        parse_name_def(p);
    }
}

/// How many words before a type or a name are read as the declaration's, as in `abstract class A`.
const MOST_WORDS: usize = 4;

/// The lookahead index of the name that the declaration at the cursor declares, on its line: after
/// its words, as in `record Item` and `enum Color`, or after its type.
fn declared_name(p: &mut Parser<'_>) -> Option<usize> {
    let mut n = usize::from(p.at(SyntaxKind::KW_MUT));
    for _ in 0..MOST_WORDS {
        let word = dispatch::decl_word_at(p, n);
        let declares = word.is_some();
        let ty = match word {
            // The type each names is declared elsewhere.
            Some(DeclWord::Impl | DeclWord::Session) => return None,
            // `cookie List<string> seen`: the name comes after a type.
            Some(DeclWord::Cookie | DeclWord::Metric) => n + 1,
            _ => n,
        };
        if let Some(ty) = type_at(p, ty, TypeNames::Foreign)
            && is_name_on_line(p, n, ty.end)
        {
            return Some(ty.end);
        }
        let next = n + 1;
        if p.nth(n) != SyntaxKind::NAME || p.nth_break_before(next) {
            return None;
        }
        if is_name_on_line(p, n, next) && (declares || !is_name_on_line(p, next, next + 1)) {
            return Some(next);
        }
        n = next;
    }
    None
}

/// Whether a name stands at lookahead token `name`, on the line of token `from`.
fn is_name_on_line(p: &mut Parser<'_>, from: usize, name: usize) -> bool {
    p.nth(name) == SyntaxKind::NAME && (from + 1..=name).all(|n| !p.nth_break_before(n))
}

/// `import { a, b as c }`, `import name` or `import * as name`, up to its `from`. The name it binds
/// is the last before a `,`, the `}`, that `from` or a line's end.
fn bump_through_import(p: &mut Parser<'_>) {
    p.bump(); // `import`
    let mut in_braces = false;
    let mut on_brace_line = false;
    // Whether a line break ends the names here, as it does before the braces. In them it does after
    // `{ a`, with no `,` at its line's end: its `}` was never written, and what's below is no name.
    let mut ends_at_break = true;
    while !(ends_at_break && p.current_break_before()) || (in_braces && p.at(SyntaxKind::R_BRACE)) {
        let token = p.current();
        if token == SyntaxKind::L_BRACE {
            on_brace_line = !p.nth_break_before(1);
        }
        let goes_on = matches!(token, SyntaxKind::L_BRACE | SyntaxKind::COMMA);
        ends_at_break = !in_braces || (on_brace_line && !goes_on);
        match token {
            SyntaxKind::L_BRACE if !in_braces => {
                in_braces = true;
                ends_at_break = false;
            }
            SyntaxKind::R_BRACE if in_braces => {
                p.bump();
                return;
            }
            SyntaxKind::NAME => {
                if p.at_contextual_kw("from") && at_string(p, 1) {
                    return;
                }
                let is_bound = p.nth_break_before(1)
                    || matches!(p.nth(1), SyntaxKind::COMMA | SyntaxKind::R_BRACE)
                    || (p.nth_is_contextual_kw(1, "from") && at_string(p, 2));
                if is_bound {
                    parse_name_def(p);
                    continue;
                }
            }
            SyntaxKind::COMMA | SyntaxKind::STAR => {}
            SyntaxKind::EOF => return,
            // `"a-b" as c`, or what no import holds.
            _ if in_braces && (at_string(p, 0) || !p.current_break_before()) => {
                p.skip_construct();
                continue;
            }
            _ => return,
        }
        p.bump();
    }
}
