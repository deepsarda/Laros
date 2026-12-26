//! The `< >` of type parameters and of type arguments, over lines: "type arguments and type
//! parameters open on the line of the name they belong to, in a header and inside parentheses too:
//! `List` above `<string> names` is an error, and a line may break anywhere inside the `< >`"
//! (Language specification → Lexical structure → Statements and line breaks, rule 2).

use crate::Entry;
use crate::reads_as::assert_goes_on;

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
