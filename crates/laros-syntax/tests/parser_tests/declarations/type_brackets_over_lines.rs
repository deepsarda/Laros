//! The `< >` of type parameters and of type arguments, over lines: "type arguments and type
//! parameters open on the line of the name they belong to, in a header and inside parentheses too:
//! `List` above `<string> names` is an error, and a line may break anywhere inside the `< >`"
//! (Language specification → Lexical structure → Statements and line breaks, rule 2).

use laros_diagnostics::Code;

use crate::reads_as::assert_goes_on;
use crate::{Entry, assert_parse, at, diag};

#[test]
fn type_parameters_and_type_arguments_may_break_anywhere_inside_their_brackets() {
    for (start, end) in [
        ("record A", " { }"),
        ("union A", " = B"),
        ("function void f", "() { }"),
        ("component C", "() { }"),
    ] {
        for (first, second) in [
            ("<", "T>"),
            ("<T", ">"),
            ("<T,", ">"),
            ("<", "T, U>"),
            ("<T", ", U>"),
            ("<T,", "U>"),
            ("<T, U", ">"),
        ] {
            assert_goes_on(
                Entry::File,
                &format!("{start}{first}"),
                &format!("{second}{end}"),
            );
        }
    }
    for (start, end) in [
        ("", " a = b"),
        ("export ", " a = b"),
        ("function ", " f() { }"),
        ("function void f(", " a) { }"),
        ("record A { ", " a }"),
        ("union A = ", " | B"),
        ("union A = type ", ""),
        ("boolean a = b is ", ""),
        ("newtype Id(", ")"),
    ] {
        for (first, second) in [
            ("Map<", "string, List<User>>"),
            ("Map<string", ", List<User>>"),
            ("Map<string,", "List<User>>"),
            ("Map<string, List<", "User>>"),
            ("Map<string, List<User", ">>"),
            ("Map<string, List<User>", ">"),
            ("Map<string, List<User>,", ">"),
        ] {
            assert_goes_on(
                Entry::File,
                &format!("{start}{first}"),
                &format!("{second}{end}"),
            );
        }
    }
}

/// Type arguments on the line below their name, in a field, a parameter, a return type and a
/// constant: each is one error at its `<`, and what stands around it is kept.
#[test]
fn type_arguments_on_the_line_below_their_name_are_one_error_each() {
    let input = concat!(
        "record A {\n",
        "  List\n",
        "  <string> a\n",
        "  number b\n",
        "}\n",
        "function void f(List\n",
        "  <string> a, number b) { }\n",
        "function List\n",
        "<string> g() { }\n",
        "List\n",
        "<string> h = b\n",
        "record Below { string s }\n",
    );
    let no_name = |nth| {
        let bracket = at(input, "<string>", nth).start;
        diag(
            Code::S020,
            bracket..bracket + 1,
            "<",
            "expected a name, found `<`",
            "Add a name here.",
        )
    };
    assert_parse(
        "type_arguments_on_the_line_below_their_name",
        Entry::File,
        input,
        &[no_name(0), no_name(1), no_name(2), no_name(3)],
    );
}
