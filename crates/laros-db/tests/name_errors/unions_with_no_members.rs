//! A union that a `;` or a line break cuts off after its name. It's one mistake, so "one mistake
//! gives one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors): its name
//! is still declared, and whatever uses it, in its file or in one that imports it, adds nothing.

use crate::{Expected, assert_errors, error, no_sign};
use laros_diagnostics::{NoteId, messages::S020};

/// The `=` that's missing behind the name `A`.
fn no_equals_sign() -> Expected {
    no_sign("=", "A")
}

#[test]
fn a_union_cut_off_by_a_semicolon_is_one_error_and_its_name_is_declared() {
    for head in ["union A", "union A<T>", "export union A"] {
        let (ty, expected) = if head.contains('<') {
            let here = S020::Bracket {
                missing: "=",
                place: NoteId::Here,
            };
            ("A<string>", error(here))
        } else {
            ("A", no_equals_sign())
        };
        let source = format!(
            "{head}«»;\nfunction {ty} f({ty} a, List<{ty}> b) {{\n  {ty} c = a\n  return c\n}}\n"
        );
        assert_errors(&[("lib/a.server.lr", &source)], &[expected]);
    }
}

#[test]
fn a_union_cut_off_by_a_semicolon_is_no_error_in_a_file_that_imports_it() {
    assert_errors(
        &[
            ("lib/a.lr", "union A«»;\n"),
            (
                "lib/b.lr",
                "import { A } from \"./a\"\nfunction A f(A a) { return a }\n",
            ),
        ],
        &[no_equals_sign()],
    );
}
