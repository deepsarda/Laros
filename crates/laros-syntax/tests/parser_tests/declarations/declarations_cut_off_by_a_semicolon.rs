//! A declaration that a `;` cuts off after any part of its header: `union A;`. A `;` ends a
//! declaration as a line break does (`end = newline | ";"`, Language specification → How to read
//! this specification → Grammar notation), so what the header still lacks is one error, right behind the
//! last token before the `;` (docs/errors.md → What an error looks like). It says what was expected, as
//! it does at the end of the file, and the declaration below stays.

use laros_diagnostics::messages::S100;
use laros_syntax::SyntaxKind;

use crate::reads_as::outline;
use crate::{Diag, Entry, at, check, diag};

/// The declaration below each one that's cut off.
const BELOW: &str = "function void below(A a) { b(a) }\n";

/// What's wrong with `head` cut off by a `;` above another declaration, if anything: its errors are
/// not `expected`, or what's below isn't read as it is alone.
fn wrong_above(head: &str, expected: impl Fn(&str) -> Diag) -> Option<String> {
    let alone: Vec<_> = check(Entry::File, BELOW).root().children().collect();
    for between in [";\n", " ;\n", "; ", ";\r\n\r\n"] {
        let input = format!("{head}{between}{BELOW}");
        let checked = check(Entry::File, &input);
        let last = checked.root().last_child();
        let stays = last.is_some_and(|last| outline(&last) == outline(&alone[0]));
        if checked.diags != [expected(&input)] || !stays {
            let below = if stays {
                ""
            } else {
                " (the one below is lost)"
            };
            return Some(format!("{input:?}{below}\n  {:?}", checked.diags));
        }
    }
    None
}

/// With all of its header there, a function lacks its body, which is said at its name. Behind a `;`, the
/// braces are no quick fix.
#[test]
fn a_function_with_only_its_body_missing_is_one_error_at_its_name() {
    for head in [
        "function void f()",
        "export function void f()",
        "expose function void f(number a) requires Viewer",
        "function void f<T>(T t) where T is Eq",
    ] {
        let wrong = wrong_above(head, |input| {
            let end = at(input, "void f", 0).end;
            let (_, header) = head.split_once("function").expect("a function");
            let example = format!("function{header} {{ … }}");
            diag(S100 { name: "f", example }, end - 1..end, "f")
        });
        assert_eq!(wrong, None);
    }
}

/// Nothing is missing here, so a `;` is only the declaration's end.
#[test]
fn a_whole_declaration_with_no_body_takes_a_semicolon() {
    for whole in [
        "tag A",
        "tag A(string a)",
        "session User",
        "cookie string seen",
        "metric Counter hits",
        "newtype A(string)",
        "union A = B",
        "union A = B | C(string s)",
        "import \"./a\"",
        "import a from \"./a\"",
    ] {
        let input = format!("{whole};\n{BELOW}");
        let checked = check(Entry::File, &input);
        assert_eq!(checked.diags, [], "{input:?}");
        assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1, "{input:?}");
    }
}
