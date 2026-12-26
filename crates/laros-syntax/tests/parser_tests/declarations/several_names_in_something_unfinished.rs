//! Names over two lines with a `,` between them are one declaration's only where a list of them can stand:
//! "It's one error, over the whole line, and every name counts as declared" (Language specification →
//! Declarations → The order of parts). The lines below a declaration that isn't finished are statements of
//! their own.

use super::several_declarations_in_one::names_declared;
use crate::statements::{no_braces, no_braces_around};
use crate::{Entry, behind, check, diag};
use laros_diagnostics::{NoteId, messages::S020};

/// A declaration that stands below, whole.
const BELOW: &str = "record R { string s }\n";

/// The next line is a statement of its own when no comma stands above it, and another declaration
/// when one does.
#[test]
fn a_line_below_an_unfinished_declaration_is_its_own_unless_a_comma_joins_them() {
    let on_its_line = "if (b) number h = 1\na = 2\n";
    let over_two = "if (b) number h = f(1,\n  2)\n";
    for (input, error) in [
        (
            on_its_line,
            no_braces_around(on_its_line, "if (b)", "if", "number h = 1"),
        ),
        (over_two, no_braces(over_two, "if (b)", "if")),
    ] {
        assert_eq!(check(Entry::Body, input).diags, [error], "{input:?}");
    }
    let below = "function void f() number h,\nrecord R { string s }\n";
    let checked = check(Entry::File, below);
    assert_eq!(
        checked.diags,
        [diag(
            S020::Bracket {
                missing: "{",
                place: NoteId::Here
            },
            behind(below, ")", 0),
            ""
        )
        .safe(" {")]
    );
    let last = checked
        .root()
        .last_child()
        .map(|node| node.text().to_string());
    assert_eq!(last.as_deref(), Some("record R { string s }"));
}

/// "A line of two or more names and nothing else" is text (Compiler → 10. The front end → The parser →
/// Where the grammar alone can't choose), and declares nothing.
#[test]
fn words_behind_a_header_with_no_brace_are_no_list_of_names() {
    for words in ["Hello there, friend", "Hello there"] {
        let input = format!("component C() {words}\n{BELOW}");
        let checked = check(Entry::File, &input);
        assert_eq!(
            checked.diags,
            [diag(
                S020::Bracket {
                    missing: "{",
                    place: NoteId::Here
                },
                behind(&input, ")", 0),
                ""
            )
            .safe(" {")],
            "{input:?}"
        );
        let text = format!("component C() §\n{BELOW}");
        let declared = names_declared((Entry::File, &text), words);
        assert_eq!(declared, [""; 0], "{input:?}");
    }
}

/// Names on two lines with a comma between them, where Laros has a list.
#[test]
fn a_list_of_names_over_two_lines_has_no_error_where_one_goes() {
    for body in [
        "f(h,\n  a)\n",
        "x = [h,\n  a]\n",
        "x = { h: 1,\n  a: 2 }\n",
        "x = (number h,\n  number a) => h\n",
        "x = () => {\n  number h = 0\n  number a = 0\n}\n",
        "if (b) {\n  number h = f(1,\n    2)\n  a = 2\n}\n",
        "number h = 0\nnumber a = 0\n",
    ] {
        assert_eq!(check(Entry::Body, body).diags, [], "{body:?}");
    }
    for file in [
        "function void f(number h,\n  number a) { }\n",
        "component C(number h,\n  number a) { <p>h,\n  a</p> }\n",
        "import { h,\n  a } from \"b\"\n",
        "record R { number h,\n  number a }\n",
        "store S {\n  number h = 0\n  mut number a = 0\n}\n",
    ] {
        assert_eq!(check(Entry::File, file).diags, [], "{file:?}");
    }
}
