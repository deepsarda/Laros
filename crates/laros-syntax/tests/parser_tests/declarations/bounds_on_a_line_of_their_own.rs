//! The bounds of type parameters on a line of their own below a header, as C#, Rust, Kotlin and Swift are
//! laid out: `where T : class`. "In v1, only a function can have a `where` clause" (Language specification
//! → Types → Generics, rule 2).

use laros_diagnostics::messages::S198;

use crate::reads_as::{assert_goes_on, without_trivia};
use crate::{Entry, at, check, diag};

#[test]
fn a_where_below_a_functions_header_is_its_own_clause() {
    let clause = "where T is Named { return l[0] }";
    let clauses = "where T is Named, U is Comparable { return l[0] }";
    for (header, clause) in [
        ("function T first<T>(List<T> l)", clause),
        ("export function T first<T, U>(List<T> l, U u)", clauses),
        // A method, and a function in a component's body.
        (
            "record R { string s }\nimpl R {\n  function T first<T>(List<T> l)",
            &format!("{clause}\n  function number one() {{ return 1 }}\n}}"),
        ),
        (
            "component A() {\n  function T first<T>(List<T> l)",
            &format!("{clause}\n  <p>a</p>\n}}"),
        ),
        // The clauses that a function may have beside it, on either side of it.
        (
            "expose function T first<T>(List<T> l) requires User",
            clause,
        ),
        (
            "expose function T first<T>(List<T> l)",
            "where T is Named requires User { return l[0] }",
        ),
    ] {
        assert_goes_on(Entry::File, header, clause);
    }
}

/// "A component can't take a `where` clause" (Declarations → Components, pages and layouts).
#[test]
fn a_where_below_a_components_header_is_the_same_error_as_on_its_line() {
    for body in [" { <p>a</p> }", "\n{\n  <p>a</p>\n}"] {
        let file = |line_break| {
            format!(
                "component A<T>(T t){line_break}where T is Named{body}\nrecord R {{ string s }}\n"
            )
        };
        let whole = check(Entry::File, &file(" "));
        for line_break in [" ", "\n", "\n  ", "\r\n\r\n  "] {
            let input = file(line_break);
            let checked = check(Entry::File, &input);
            let clause = "where T is Named";
            let end = at(&input, "(T t)", 0).end;
            let error = diag(
                S198::LimitElsewhere { name: "T" },
                at(&input, clause, 0),
                clause,
            )
            .safe_over(end..at(&input, clause, 0).end, "");
            assert_eq!(checked.diags, [error], "{input:?}");
            assert_eq!(
                without_trivia(&checked.root()),
                without_trivia(&whole.root()),
                "{input:?}"
            );
        }
    }
}
