//! `void` where the type of a value goes. A variable can't have it, as a field or a parameter can't
//! (Language specification → Types → Writing types, rule 4). The name is declared all the
//! same, so whatever uses it below gives nothing more.

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::parser::{Parser, decls};

/// The index after the `void`, or the `void?`, at lookahead token `n`.
pub(super) fn scan(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    let nullable = p.nth(n + 1) == SyntaxKind::QUESTION;
    (p.nth(n) == SyntaxKind::KW_VOID).then(|| n + 1 + usize::from(nullable))
}

/// Whether `void` and a name stand at lookahead token `n`, on one line.
pub(super) fn is_before_name(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::KW_VOID
        && p.nth(n + 1) == SyntaxKind::NAME
        && !p.nth_break_before(n + 1)
}

/// Reports the `void` that stands as the type of the value called `name`.
pub(super) fn report(p: &mut Parser<'_>, void: TextRange, name: TextRange) {
    p.error_at(Code::S102, void, [p.quote(name)]);
}

/// The type of a name that has no `=` right after it, or, as one error, the `void` in its place. A
/// type written as another language writes it, `string[]`, is one error too.
pub(super) fn parse_type_or_void(p: &mut Parser<'_>) {
    if !is_before_name(p, 0) {
        let _ = decls::parse_type_node(p);
        return;
    }
    let (void, name) = (p.current_range(), p.nth_range(1));
    report(p, void, name);
    let err = p.start();
    p.bump(); // `void`
    err.complete(p, SyntaxKind::ERROR);
}
