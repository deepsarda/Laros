//! `else (b) { … }` is read as `else if (b) { … }` (Language specification → Statements: `IfStmt`), so its
//! condition and its block use the names they hold: one that's declared nowhere is reported, and no other.

use std::slice::from_ref;

use laros_diagnostics::{NoteId, messages::S020};

use crate::{assert_errors, error, unknown, unknown_function};

#[test]
fn the_names_of_a_condition_whose_if_is_forgotten_are_looked_up() {
    let no_if = error(S020::WithAdvice {
        expected: NoteId::Quoted.with(["if"]),
        found: NoteId::Quoted.with(["("]),
        fix: NoteId::WriteIt.with(["else if (waiting) { … }"]),
    });
    let file = |params: &str, header: &str, block: &str| {
        format!(
            "function void g() {{ }}\nfunction void f({params}) {{\n  if (a) {{ g() }} else {header} {{ {block} }}\n}}\n"
        )
    };
    let known = file("boolean a, boolean waiting", "«(»waiting)", "g()");
    assert_errors(&[("lib/a.lr", &known)], from_ref(&no_if));
    let declared_nowhere = file("boolean a", "«(»«waiting»)", "«refresh»()");
    assert_errors(
        &[("lib/a.lr", &declared_nowhere)],
        &[no_if, unknown("waiting", None), unknown_function("refresh")],
    );
}
