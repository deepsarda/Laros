//! A slip in the type parameters, the parameters or the type arguments of a declaration, or in the
//! parameters of a lambda. "Each list parser knows the tokens that end it … it reports one error,
//! then leaves a token of the set to the parent" (Compiler → 10. The front end → The parser →
//! Recovery, item 1): the list ends where it was meant to, and the body after it stays.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S095, S103},
};

use crate::{Diag, Entry, assert_errors, assert_parse, at, behind, check, diag};

/// The error at the opener that ends `before`, which nothing closes.
fn left_open(input: &str, before: &str) -> Diag {
    let end = at(input, before, 0).end;
    diag(
        S021::Bracket {
            open: "(",
            close: ")",
        },
        end - 1..end,
        "(",
    )
}

/// `<T extends Named>` is TypeScript's bound, `<string T>` a type before the name, and in the
/// third the `>` and the `( )` were never written.
#[test]
fn type_parameters_with_a_bound_a_type_or_no_end_are_one_error_and_the_body_stays() {
    let input = concat!(
        "component List<T extends Named>(T a) { <p>a</p> }\n",
        "component Row<string T>(T a) { <p>a</p> }\n",
        "component Cell<T, U {\n",
        "  <p>a</p>\n",
        "}\n",
        "function T first<T(List<T> xs) { return xs[0] }\n",
        "record R { string s }\n",
    );
    assert_parse(
        "type_parameters_with_a_slip",
        Entry::File,
        input,
        &[
            diag(
                S020::WithAdvice {
                    expected: NoteId::Quoted.with([">"]),
                    found: NoteId::Quoted.with(["extends Named"]),
                    fix: NoteId::RemoveIt.with(["extends Named"]),
                },
                at(input, "extends Named", 0),
                "extends Named",
            ),
            diag(S095 { name: "string" }, at(input, "string", 0), "string"),
            diag(
                S020::Bracket {
                    missing: ">",
                    place: NoteId::AfterWord.with(["U"]),
                },
                behind(input, "U", 0),
                "",
            ),
            diag(
                S020::Bracket {
                    missing: ">",
                    place: NoteId::AfterWord.with(["T"]),
                },
                behind(input, "T", 6),
                "",
            ),
        ],
    );
}

/// A type with no name, a name with no type after its colon, empty parentheses where a parameter
/// goes, and words that were meant as a note.
#[test]
fn a_parameter_that_isnt_a_type_and_a_name_is_one_error_and_the_body_stays() {
    let input = concat!(
        "function void f(Id) { }\n",
        "function void g(a: ) { }\n",
        "function void h(()) { }\n",
        "page P( { }\n",
        "component C(\n",
        "  see the docs\n",
        ") { <p>a</p> }\n",
        "record R { string s }\n",
    );
    assert_parse(
        "parameters_with_a_slip",
        Entry::File,
        input,
        &[
            diag(
                S020::NameAfterAType { kind: "parameter" },
                behind(input, "Id", 0),
                "",
            ),
            diag(
                S103 {
                    name: "a",
                    what: NoteId::Type,
                    fix: NoteId::WriteItBeforeTheName.with(["string a"]),
                },
                at(input, "a:", 0).start..at(input, "a:", 0).start + 1,
                "a",
            ),
            diag(
                S020::Bracket {
                    missing: "=>",
                    place: NoteId::Here,
                },
                behind(input, ")", 2),
                "",
            ),
            diag(
                S021::Bracket {
                    open: "(",
                    close: ")",
                },
                at(input, "(", 4),
                "(",
            )
            .safe_over(behind(input, "(", 4), ")"),
            diag(
                S020::Comma {
                    place: NoteId::AfterWord.with(["the"]),
                },
                behind(input, "the", 0),
                "",
            )
            .safe(","),
        ],
    );
}

#[test]
fn each_parenthesis_open_at_the_files_end_is_an_error_of_its_line() {
    let input = "function void f(\n  void done(";
    assert_errors(
        Entry::File,
        input,
        &[left_open(input, "f("), left_open(input, "done(")],
    );
    let on_one_line = "function void f((";
    let checked = check(Entry::File, on_one_line);
    let [first, second] = ["f(", "f(("].map(|before| left_open(on_one_line, before));
    assert_eq!(checked.diags, std::slice::from_ref(&first));
    assert_eq!(checked.found[..2], [first, second]);
}

/// The first is a value and its type, the second only the type: neither loses what comes after
/// the `>` that isn't there. After a type argument comes the next one's `,` or the `>` (Types →
/// Writing types).
#[test]
fn type_arguments_with_no_end_are_one_error_and_what_follows_them_stays() {
    let input = concat!(
        "List<string b = c\n",
        "Foo<Bar(x)\n",
        "record R { string s }\n",
    );
    let expected = [
        diag(S021::Types {}, at(input, "<", 0), "<"),
        diag(S021::Types {}, at(input, "<", 1), "<"),
    ];
    assert_parse("type_arguments_with_no_end", Entry::File, input, &expected);
}

/// A lambda with no parameters is `() => …`: `void` is never a parameter's type.
#[test]
fn void_as_a_lambdas_only_parameter_is_one_error_and_the_lambda_stays() {
    let input = "xs.map((void) => 1)\nh()\n";
    assert_parse(
        "lambda_of_void",
        Entry::Body,
        input,
        &[diag(
            S020::Leftover {
                found: NoteId::Quoted.with(["void"]),
            },
            at(input, "void", 0),
            "void",
        )],
    );
}
