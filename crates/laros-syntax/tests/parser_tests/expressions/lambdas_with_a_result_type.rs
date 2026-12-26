//! "The compiler infers only two things: a lambda's return type, and …" (Language specification →
//! Types), so none is written. TypeScript's, after the parameters, is the same one error whether
//! the lambda has parameters or not: its fix takes the type out, and what's left is the lambda.

use laros_diagnostics::{NoteId, messages::S020};

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, at, diag};

/// The error at the colon of `ty`, a colon and a type.
fn result_type(input: &str, ty: &str) -> Diag {
    let colon = at(input, ty, 0).start;
    diag(
        S020::WithAdvice {
            expected: NoteId::Quoted.with(["=>"]),
            found: NoteId::Quoted.with([":"]),
            fix: NoteId::RemoveIt.with([ty]),
        },
        colon..colon + 1,
        ":",
    )
}

/// `text` holds the result type `ty`, and reads as it does without it.
fn assert_one_error(entry: Entry, text: &str, ty: &str) {
    let meant = text.replacen(ty, "", 1);
    assert_ne!(text, meant);
    assert_reads_as(entry, text, &meant, &[ty], &[result_type(text, ty)]);
}

#[test]
fn a_result_type_after_empty_parentheses_is_one_error_and_the_lambda_stays() {
    for (line, ty) in [
        ("number x = (): number => 1", ": number"),
        ("x = (): number => 1", ": number"),
        ("x = (): List<number> => [1]", ": List<number>"),
        ("x = (): number? => null", ": number?"),
        ("x = (): void => { g() }", ": void"),
        ("x = (): number => {\n  g()\n  return 1\n}", ": number"),
        ("return (): number => 1", ": number"),
        ("f((): void => g())", ": void"),
        ("f(1, (): number => 1, 2)", ": number"),
        ("x = [(): number => 1, h]", ": number"),
    ] {
        assert_one_error(Entry::Body, &format!("{line}\ny = 2\n"), ty);
    }
    assert_one_error(
        Entry::Content,
        "<button on:click=@{(): void => save()}>x</button>\n<p>y</p>\n",
        ": void",
    );
    assert_one_error(
        Entry::File,
        "function void f() {\n  g((): number => 1)\n}\nrecord R { string s }\n",
        ": number",
    );
}

#[test]
fn a_result_type_after_parameters_is_the_same_error() {
    for (line, ty) in [
        ("x = (number a): number => a", ": number"),
        (
            "x = (number a, string b): List<string> => [b]",
            ": List<string>",
        ),
        ("f((number a): void => { g(a) }, 1)", ": void"),
    ] {
        assert_one_error(Entry::Body, &format!("{line}\ny = 2\n"), ty);
    }
}
