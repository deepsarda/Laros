//! Several names in one declaration, over two lines, where something around them isn't finished: a
//! header with no `{` yet, or a block that nothing closes. "It's one error, over the whole line, and
//! every name counts as declared" (Language specification → Declarations → The order of parts), there
//! too, and "one mistake gives one message" (Compiler → 12. Diagnostics → What stops a flood of
//! follow-on errors): the names on the next line are the declaration's, so they have none.
//!
//! What isn't finished around them is a mistake of its own. On the list's line it stands first, so it's
//! the one that's shown, and the list's is recorded (docs/errors.md → One error for a line).

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S021, S103},
};

use super::missing_before;
use super::several_declarations_in_one::names_declared;
use super::several_names_after_one_type::one_name_only;
use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::statements::{no_braces, no_braces_around};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// A declaration that stands below, whole.
const BELOW: &str = "record R { string s }\n";

/// The error where the `{` is missing, before the `word` that stands there.
fn no_brace(input: &str, word: &str) -> Diag {
    missing_before(input, "`{`", word, 0)
}

/// The error of the first `opener` of `input`, which nothing closes.
fn never_closed(input: &str, opener: &str, fix: impl Into<Arg>) -> Diag {
    diag(
        S021 {
            open: opener,
            close: fix,
        },
        at(input, opener, 0),
        opener,
    )
}

/// The one error of the list `written` in `input`.
fn several(input: &str, written: &str, declarations: &[&str]) -> Diag {
    let declarations: Vec<String> = declarations.iter().map(|d| (*d).to_owned()).collect();
    one_name_only(at(input, written, 0).start, written, &declarations)
}

/// Headers with no `{`, the list behind each, the word it starts with, and its declarations.
const BEHIND_A_HEADER: [(&str, &str, &str, &[&str]); 12] = [
    (
        "function void f()",
        "number h,\na",
        "number",
        &["number h = 0", "number a = 0"],
    ),
    (
        "function void f()",
        "number h, a",
        "number",
        &["number h = 0", "number a = 0"],
    ),
    (
        "function void f()",
        "number h = 1,\n  z = 2,\n  y = 3",
        "number",
        &["number h = 1", "number z = 2", "number y = 3"],
    ),
    (
        "function void f()",
        "number h,\na, b",
        "number",
        &["number h = 0", "number a = 0", "number b = 0"],
    ),
    (
        "function void f()",
        "List<string> h,\na",
        "List",
        &["List<string> h = []", "List<string> a = []"],
    ),
    (
        "component C()",
        "number h = 1,\nz = 2",
        "number",
        &["number h = 1", "number z = 2"],
    ),
    // The record below is the type.
    ("component C()", "R h,\na", "R", &["R h = …", "R a = …"]),
    (
        "layout M()",
        "string c = \"\",\nz",
        "string",
        &["string c = \"\"", "string z = \"\""],
    ),
    (
        "page P()",
        "string c = \"\",\nz",
        "string",
        &["string c = \"\"", "string z = \"\""],
    ),
    (
        "test \"a\"",
        "number h,\na",
        "number",
        &["number h = 0", "number a = 0"],
    ),
    (
        "store S",
        "number h,\na",
        "number",
        &["number h = 0", "number a = 0"],
    ),
    (
        "store S",
        "mut number h = 1,\na = 2",
        "mut",
        &["mut number h = 1", "mut number a = 2"],
    ),
];

/// What's wrong with `written` between `above` and `below`, if anything: the errors found aren't `both`,
/// that of what isn't finished and the list's, or what's shown isn't the first of each line, `below` isn't
/// what it is alone, or not every name of `declarations` is declared.
fn wrong_in(
    (entry, above, below): (Entry, &str, &str),
    written: &str,
    declarations: &[&str],
    both: impl Fn(&str) -> [Diag; 2],
) -> Option<String> {
    let text = format!("{above}§\n{below}");
    let input = text.replace('§', written);
    let checked = check(entry, &input);
    let last = |root: &laros_syntax::SyntaxNode| {
        root.last_child()
            .map(|node| (node.kind(), node.text().to_string(), without_trivia(&node)))
    };
    let stays = below.is_empty() || last(&checked.root()) == last(&check(entry, below).root());
    let names: Vec<&str> = declarations
        .iter()
        .map(|d| d.split(" = ").next().expect("a type and a name"))
        .map(|d| d.rsplit(' ').next().expect("a name"))
        .collect();
    let declared = names_declared((entry, &text), written);
    let both = both(&input);
    let share_a_line = !input[both[0].at.end..both[1].at.start].contains('\n');
    let shown = if share_a_line { &both[..1] } else { &both };
    if checked.diags == shown && checked.found == both && stays && declared == names {
        return None;
    }
    Some(format!(
        "{input:?}\n  what's below stays: {stays}, declares {declared:?}\n  {:?}\n  found {:?}",
        checked.diags, checked.found
    ))
}

#[test]
fn a_list_behind_a_header_with_no_brace_is_one_error_behind_the_headers() {
    let mut wrong = Vec::new();
    for (header, written, word, declarations) in BEHIND_A_HEADER {
        let place = (Entry::File, &*format!("{header} "), BELOW);
        wrong.extend(wrong_in(place, written, declarations, |input| {
            [no_brace(input, word), several(input, written, declarations)]
        }));
    }
    let two: &[&str] = &["number h = 0", "number a = 0"];
    let statements = ["if (b)", "for (T b of c)", "while (b)"];
    for header in statements {
        let word = header.split(' ').next().expect("a word");
        for written in ["number h,\na", "number h, a"] {
            let place = (Entry::Body, &*format!("{header} "), "g(1)\n");
            wrong.extend(wrong_in(place, written, two, |input| {
                [no_braces(input, header, word), several(input, written, two)]
            }));
        }
    }
    assert_none(&wrong, BEHIND_A_HEADER.len() + statements.len() * 2);
}

/// The block ends above the declaration below it, and there's no other line for the list's end.
#[test]
fn a_list_in_a_block_that_nothing_closes_is_one_error_beside_the_blocks() {
    let two: &[&str] = &["number h = 0", "number a = 0"];
    let mut wrong = Vec::new();
    let places = [
        (Entry::File, "function void f() {\n  ", BELOW),
        (Entry::File, "component C() {\n  ", BELOW),
        (Entry::File, "page P() {\n  ", BELOW),
        (Entry::File, "layout M() {\n  ", BELOW),
        (Entry::File, "store S {\n  ", BELOW),
        (Entry::File, "function void f() {\n  ", ""),
        (Entry::Body, "if (b) {\n  ", ""),
        (Entry::Body, "for (T b of c) {\n  ", ""),
        (Entry::Body, "() => { ", ""),
        (Entry::Body, "x = () => {\n  ", ""),
    ];
    for place in places {
        for written in ["number h,\na", "number h,\n  a", "number h, a"] {
            wrong.extend(wrong_in(place, written, two, |input| {
                let fix = Arg::from(NoteId::CloseBlock);
                [never_closed(input, "{", fix), several(input, written, two)]
            }));
        }
    }
    assert_none(&wrong, places.len() * 3);
}

/// The same block with its `}` has the list's error alone.
#[test]
fn a_list_in_a_block_that_is_closed_is_the_one_error() {
    let two: &[&str] = &["number h = 0", "number a = 0"];
    for (entry, text) in [
        (
            Entry::File,
            "function void f() {\n  §\n}\nrecord R { string s }\n",
        ),
        (Entry::File, "component C() {\n  §\n}\n"),
        (Entry::File, "store S {\n  §\n}\n"),
        (Entry::Body, "if (b) {\n  §\n}\n"),
        (Entry::Body, "x = () => {\n  §\n}\n"),
        (Entry::File, "§\nrecord R { string s }\n"),
    ] {
        for written in ["number h,\na", "number h, a"] {
            let input = text.replace('§', written);
            assert_eq!(
                check(entry, &input).diags,
                [several(&input, written, two)],
                "{input:?}"
            );
        }
    }
}

/// What the header itself has wrong is an error of its own, and stands first.
#[test]
fn a_list_behind_a_function_with_no_return_type_and_no_brace_is_whole() {
    let input = "function f() number h,\na\nrecord R { string s }\n";
    let no_type = diag(
        S103 {
            name: "f",
            what: NoteId::ReturnType,
            fix: NoteId::WriteItBeforeTheName.with(["function void f()"]),
        },
        at(input, "f", 1),
        "f",
    );
    let checked = assert_parse(
        "several_names_behind_a_function_with_no_brace",
        Entry::File,
        input,
        std::slice::from_ref(&no_type),
    );
    let list = several(input, "number h,\na", &["number h = 0", "number a = 0"]);
    assert_eq!(checked.found, [no_type, no_brace(input, "number"), list]);
}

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
    assert_eq!(checked.diags, [no_brace(below, "number")]);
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
        assert_eq!(checked.diags, [no_brace(&input, "Hello")], "{input:?}");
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
