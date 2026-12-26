//! `extends` and `implements`, or C#'s `:`, on a line of their own, where a long header is broken. They
//! start no statement and no declaration of Laros's, so the header goes on, and the
//! declaration reads as it does on one line: "one error at its first word", which has nothing to say
//! of the line below (Language specification → Declarations → The order of parts).

use laros_diagnostics::{Arg, NoteId, messages::S020};

use crate::reads_as::without_trivia;
use crate::{Diag, Entry, at, check, diag};

/// Declarations with `¶` for each place where the header may be broken.
const DECLARATIONS: [&str; 17] = [
    "class User¶extends Base { }",
    "class User¶implements Named { }",
    "class User¶extends Base¶implements Named { }",
    "class User¶implements Named, Sized { name = 1; f() { } }",
    "class User<T>¶extends Base<T> { }",
    "struct User¶extends Base { }",
    "abstract class Shape¶extends Base { }",
    "public class User¶extends Base¶implements A, B { }",
    "export class User¶extends Base { }",
    // C# has a `:` for both.
    "class User¶: Base { }",
    "public class User¶: Base, INamed { }",
    "public class User<T>¶: Base<T>, INamed { public int one() { return 1; } }",
    "class User¶: Base\n{\n  a = 1\n}",
    "interface Props¶extends Base { title: string }",
    "interface Props¶extends A, B { title: string; age?: number }",
    "interface Props<T>¶extends Base<T> { title: T }",
    "export interface Props¶extends Base { title: string }",
];

/// Files with `§` for the declaration.
const FILES: [&str; 4] = [
    "§\nrecord R { string s }\n",
    "number n = 1\n\n§\n\nfunction void f() { g() }\n",
    "component C() { <p>a</p> }\n§\ncomponent D() { <C /> }\n",
    "record R { string s }\n§",
];

/// An error of `input` as it is with a space for each `line_break`: where it starts, its text with single
/// spaces, and what it says.
fn on_one_line(input: &str, line_break: &str, diag: &Diag) -> Diag {
    let start = input[..diag.at.start].replace(line_break, " ").len();
    let text = diag.text.split_whitespace().collect::<Vec<_>>().join(" ");
    Diag {
        at: start..start + text.len(),
        text,
        ..diag.clone()
    }
}

#[test]
fn a_header_broken_before_its_bases_reads_as_on_one_line() {
    for file in FILES {
        for declaration in DECLARATIONS {
            let one_line = file.replace('§', &declaration.replace('¶', " "));
            let whole = check(Entry::File, &one_line);
            let expected: Vec<_> = whole
                .diags
                .iter()
                .map(|diag| on_one_line(&one_line, " ", diag))
                .collect();
            assert_eq!(expected.len(), 1, "{declaration:?}: {expected:?}");
            for line_break in ["\n", "\n    ", "\r\n  "] {
                let input = file.replace('§', &declaration.replace('¶', line_break));
                let checked = check(Entry::File, &input);
                let found: Vec<_> = checked
                    .diags
                    .iter()
                    .map(|diag| on_one_line(&input, line_break, diag))
                    .collect();
                assert_eq!(found, expected, "{input:?}");
                assert_eq!(
                    without_trivia(&checked.root()),
                    without_trivia(&whole.root()),
                    "{input:?}"
                );
            }
        }
    }
}

/// An interface of functions is Laros's own up to its base, so its error is there, on the next line.
#[test]
fn a_base_on_the_line_below_an_interface_of_functions_is_the_error() {
    let base = "extends Base";
    for file in FILES {
        let whole = file.replace(
            '§',
            &format!("interface Named {base} {{ function void f() }}"),
        );
        let whole = check(Entry::File, &whole);
        for line_break in ["\n", "\n    ", "\r\n  "] {
            let header = format!("interface Named{line_break}");
            let input = file.replace('§', &format!("{header}{base} {{ function void f() }}"));
            let start = at(&input, base, 0).start;
            let checked = check(Entry::File, &input);
            assert_eq!(
                checked.diags,
                [diag(
                    S020::WithAdvice {
                        expected: NoteId::Quoted.with(["{"]),
                        found: NoteId::Quoted.with(["extends Base"]),
                        fix: NoteId::WithTheFunctionsOf.with([
                            Arg::from("interface Named { … }"),
                            NoteId::Quoted.with(["Base"])
                        ])
                    },
                    start..start + base.len(),
                    base
                )],
                "{input:?}"
            );
            assert_eq!(
                without_trivia(&checked.root()),
                without_trivia(&whole.root()),
                "{input:?}"
            );
        }
    }
}

/// With no declaration above them they are names, like any other word.
#[test]
fn extends_and_implements_below_anything_else_are_names() {
    let input = concat!(
        "number extends = 1\n",
        "record User { string implements }\n",
        "function number f(User u) {\n",
        "  extends = 2\n",
        "  implements(u.implements)\n",
        "  return extends\n",
        "}\n",
    );
    assert_eq!(check(Entry::File, input).diags, []);
}
