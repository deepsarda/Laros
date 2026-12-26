//! The bounds of type parameters on a line of their own below a header, as C#, Rust, Kotlin and Swift are
//! laid out: `where T : class`. "In v1, only a function can have a `where` clause" (Language specification
//! → Types → Generics, rule 2).

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::reads_as::{assert_goes_on, without_trivia};
use crate::{Entry, check, diag};

/// The words before the `{` of a type of Laros's own are the error, on the line below as on its line.
#[test]
fn bounds_below_the_header_of_a_type_of_laross_are_the_error() {
    let mut wrong = Vec::new();
    let types = [
        "record Repo<T> § { T a }\nrecord R { string s }\n",
        "number n = 1\nrecord Repo<T> §\n{\n  T a\n}\nrecord R { string s }\n",
        "interface Shape §\n{\n  function number area()\n}\nrecord R { string s }\n",
        "record R { string s }\nimpl Shape for R §\n{\n  function number area() { return 1 }\n}\n",
    ];
    let bounds = [
        "where T : class",
        "where T : class, new()",
        "where T: Named",
        // Laros's own clause, where only a function may have one.
        "where T is Named",
        "where T is Named, T is Comparable",
    ];
    for file in types {
        for bound in bounds {
            for line_break in [" ", "\n", "\n    ", "\r\n  "] {
                let file = file.replace(" §", &format!("{line_break}§"));
                wrong.extend(differs((Entry::File, &file), bound, "", |start| {
                    let end = start + bound.len();
                    let found = NoteId::This;
                    let leftover = diag(S020::Leftover { found }, start..end, bound);
                    // A space behind it goes too.
                    if file.contains("§ ") {
                        leftover.not_safe_over(start..end + 1, "")
                    } else if line_break == " " {
                        leftover.not_safe_over(start - 1..end, "")
                    } else {
                        leftover.not_safe("")
                    }
                }));
            }
        }
    }
    assert_none(&wrong, 4 * types.len() * bounds.len());
}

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
        ("function T first<T>(List<T> l) requires User", clause),
        (
            "function T first<T>(List<T> l)",
            "where T is Named requires User { return l[0] }",
        ),
    ] {
        assert_goes_on(Entry::File, header, clause);
    }
}

/// The grammar takes a clause there too: `ComponentDecl = "component" … { Clause } Body` (Declarations →
/// Components, pages and layouts). That "a component can't have a where clause in this
/// version" isn't the parser's to say.
#[test]
fn a_where_below_a_components_header_is_read_as_on_its_line() {
    for body in [" { <p>a</p> }", "\n{\n  <p>a</p>\n}"] {
        let file = |line_break| {
            format!(
                "component A<T>(T t){line_break}where T is Named{body}\nrecord R {{ string s }}\n"
            )
        };
        let whole = check(Entry::File, &file(" "));
        let clauses = whole.count(SyntaxKind::CLAUSE);
        assert_eq!(clauses, 1);
        for line_break in ["\n", "\n  ", "\r\n\r\n  "] {
            let input = file(line_break);
            let checked = check(Entry::File, &input);
            assert_eq!(checked.diags.len(), whole.diags.len(), "{input:?}");
            assert_eq!(
                without_trivia(&checked.root()),
                without_trivia(&whole.root()),
                "{input:?}"
            );
        }
    }
}
