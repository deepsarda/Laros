//! An interface lists function signatures and an `impl` its functions (`InterfaceDecl =
//! "interface" type_identifier "{" Lines(FunctionSig) "}"`, Language specification → Types →
//! Interfaces). In the interface, `Self` stands for the type that implements it; the `impl` writes
//! that type's own name (rule 1).
//! A member line that isn't one is one error and one error node (Compiler → 10. The front end →
//! The parser → Recovery, rule 1), whose own balanced braces never close the declaration around it
//! (rule 2). One that lacks only its `function` is told to write it, as in a body (see
//! `functions_without_their_word`).

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S156},
};
use laros_syntax::SyntaxKind;

use crate::reads_as::assert_reads_as;
use crate::{Entry, assert_parse, at, diag};

#[test]
fn self_in_an_interfaces_signatures_parses_as_a_type() {
    let input = concat!(
        "interface Shape {\n",
        "  function number area()\n",
        "  function Self scaled(number by)\n",
        "  function boolean same(Self other)\n",
        "}\n",
    );
    let checked = assert_parse("interface_with_self", Entry::File, input, &[]);
    assert_eq!(checked.count(SyntaxKind::INTERFACE_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::PARAM), 2);
}

#[test]
fn an_impl_of_an_interface_parses_its_functions_types() {
    let input = concat!(
        "impl Shape for Square {\n",
        "  function Square scaled(number by) { return x }\n",
        "  function boolean same(Square other) { return true }\n",
        "}\n",
    );
    let checked = assert_parse("impl_of_an_interface", Entry::File, input, &[]);
    assert_eq!(checked.count(SyntaxKind::IMPL_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
}

/// `FunctionSig = "function" ReturnType identifier …`: without its first word, as Java writes it, it's
/// one error over the type and the name.
#[test]
fn a_signature_without_function_is_one_error_over_its_line() {
    let input = "interface Shape {\n  number area()\n  function number size()\n}\n";
    let checked = assert_parse(
        "interface_signature_without_function",
        Entry::File,
        input,
        &[diag(
            S156 {
                word: "number area(…)",
                fix: NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function number area()"),
                ]),
            },
            at(input, "number area", 0),
            "number area",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::INTERFACE_DECL), 1);
}

/// An operator that stands only between two values can start nothing, so the fix offers to remove it
/// too.
#[test]
fn a_run_of_operators_in_an_interface_is_one_error() {
    let input = "interface Shape { + - * }\n";
    let checked = assert_parse(
        "interface_operator_run",
        Entry::File,
        input,
        &[diag(
            S020 {
                expected: NoteId::AFunctionSignature,
                found: NoteId::Quoted.with(["+"]),
                fix: NoteId::RemoveOrWriteInItsPlace.with([
                    NoteId::Quoted.with(["+"]),
                    Arg::from(NoteId::AFunctionSignature),
                ]),
            },
            at(input, "+", 0),
            "+",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
}

/// The broken member's own `{ … }` is balanced inside its error node, so the impl's `}`
/// still closes the impl.
#[test]
fn a_function_without_function_in_an_impl_is_one_error_and_keeps_the_impls_brace() {
    let input = "impl Shape for Square {\n  number area() { return 1 }\n}\nnumber b = 2\n";
    let checked = assert_parse(
        "impl_function_without_function",
        Entry::File,
        input,
        &[diag(
            S156 {
                word: "number area(…)",
                fix: NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function number area() { … }"),
                ]),
            },
            at(input, "number area", 0),
            "number area",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::IMPL_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1);
}

/// The error node takes tokens "until one fits again" (rule 1), and `function` starts a signature,
/// so the one after it on the same line stays.
#[test]
fn a_signature_without_function_leaves_the_signature_after_it_on_its_line_whole() {
    for (input, meant, params) in [
        (
            "interface I { number g() function void z() }\nrecord R { string s }\n",
            "interface I { function void z() }\nrecord R { string s }\n",
            "()",
        ),
        (
            "interface I {\n  number g(string a) function void z()\n  function void y()\n}\n",
            "interface I {\n  function void z()\n  function void y()\n}\n",
            "(string a)",
        ),
    ] {
        assert_reads_as(
            Entry::File,
            input,
            meant,
            &[&format!("number g{params}")],
            &[diag(
                S156 {
                    word: "number g(…)",
                    fix: NoteId::WriteOneLike.with([
                        Arg::from(NoteId::AFunction),
                        Arg::from(format!("function number g{params}")),
                    ]),
                },
                at(input, "number g", 0),
                "number g",
            )],
        );
    }
}

#[test]
fn a_function_without_function_in_an_impl_leaves_the_function_after_it_on_its_line_whole() {
    let input = "impl R { number g() { return 1 } function void z() { } }\nrecord R { string s }\n";
    let meant = "impl R { function void z() { } }\nrecord R { string s }\n";
    assert_reads_as(
        Entry::File,
        input,
        meant,
        &["number g() { return 1 }"],
        &[diag(
            S156 {
                word: "number g(…)",
                fix: NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AFunction),
                    Arg::from("function number g() { … }"),
                ]),
            },
            at(input, "number g", 0),
            "number g",
        )],
    );
}
