//! Where a placeholder is an error in an example too: the places code isn't left out, and an
//! item's line another item already stands on. And what a file's parse says of one where only a
//! constant, an entry or a parameter could stand.

use laros_diagnostics::{
    Message, NoteId,
    messages::{S020, S067},
};

use super::InAFile::Value;
use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, check, diag};

/// Asserts that `input`'s complete diagnostics are `expected` as an example and as a file.
fn assert_an_error_everywhere(input: &str, expected: &[Diag]) {
    assert_errors(Entry::Example, input, expected);
    assert_eq!(
        check(Entry::File, input).diags,
        expected,
        "diagnostics of the file {input:?}"
    );
}

#[test]
fn a_value_inside_a_case_pattern() {
    let input = concat!(
        "function number f(Result r) {\n",
        "  return match (r) {\n",
        "    Failed(...) => 1\n",
        "  }\n",
        "}\n",
    );
    assert_an_error_everywhere(
        input,
        &[diag(
            S020::Leftover {
                found: NoteId::Quoted.with(["..."]),
            },
            at(input, "...", 0),
            "...",
        )],
    );
}

#[test]
fn an_imported_name() {
    let input = concat!(
        "import { ... } from \"./x\"\n",
        "import { a, ... } from \"./y\"\n",
    );
    assert_an_error_everywhere(
        input,
        &[
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with(["..."]),
                },
                at(input, "...", 0),
                "...",
            ),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with(["..."]),
                },
                at(input, "...", 1),
                "...",
            ),
        ],
    );
}

#[test]
fn a_type_argument() {
    let input = concat!(
        "function void f(List<...> xs) {\n",
        "  Map<string, ...> m = {}\n",
        "}\n",
    );
    assert_an_error_everywhere(
        input,
        &[
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with(["..."]),
                },
                at(input, "...", 0),
                "...",
            ),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with(["..."]),
                },
                at(input, "...", 1),
                "...",
            ),
        ],
    );
}

/// A placeholder is an item like any other, so on another item's line it needs a `;` before it.
#[test]
fn an_item_on_another_items_line() {
    let input = concat!(
        "function number f(Shape s) {\n",
        "  g() ...\n",
        "  return match (s) {\n",
        "    Circle(r) => r ...\n",
        "  }\n",
        "}\n",
        "record A { string id } ...\n",
    );
    let not_ended = |says: Message, nth: usize, line_break: &str| {
        let place = at(input, "...", nth);
        let start = place.start;
        diag(says, place, "...").not_safe_over(start - 1..start, line_break)
    };
    assert_errors(
        Entry::Example,
        input,
        &[
            not_ended(S067::TwoThings {}.into(), 0, "\n  "),
            not_ended(S067::TwoCases {}.into(), 1, "\n    "),
            not_ended(S067::TwoThings {}.into(), 2, "\n"),
        ],
    );
}

/// `...` before the last value of a `@{ }` is the one mistake: it isn't Laros. That it's no
/// constant either (S031) would be a second message for it. In an example it's code left out.
#[test]
fn a_placeholder_before_an_insertions_value_is_one_error_in_a_file_and_none_in_an_example() {
    let input = concat!(
        "component C() {\n",
        "  <p title=@{ ...; x }>@{\n",
        "    ...\n",
        "    x\n",
        "  }</p>\n",
        "}\n",
    );
    assert_parse(
        "placeholder_before_an_insertions_value",
        Entry::Example,
        input,
        &[],
    );
    assert_eq!(
        check(Entry::File, input).diags,
        [0, 1].map(|nth| Value.diag(at(input, "...", nth), "..."))
    );
}

/// Each line below is one mistake in a file, its `...`: a run of broken text is one error
/// (Compiler → The front end → Recovery, item 1), and nothing else on the line is broken.
fn assert_one_error_in_a_file(name: &str, line: &str) {
    let input = format!("function void f() {{\n  {line}\n}}\n");
    assert_parse(name, Entry::Example, &input, &[]);
    assert_eq!(
        check(Entry::File, &input).diags,
        [Value.diag(at(&input, "...", 0), "...")],
        "diagnostics of the file {input:?}"
    );
}

#[test]
fn a_map_entry_left_out_is_one_error_in_a_file() {
    assert_one_error_in_a_file(
        "placeholder_map_entry",
        "Map<string, number> m = { \"a\": 1, ... }",
    );
}

#[test]
fn a_value_in_braces_left_out_is_one_error_in_a_file() {
    assert_one_error_in_a_file(
        "placeholder_in_empty_braces",
        "Map<string, number> m = { ... }",
    );
}

#[test]
fn a_lambdas_parameters_left_out_are_one_error_in_a_file() {
    assert_one_error_in_a_file("placeholder_lambda_parameters", "g((...) => 1, 2)");
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_still_an_error() {
    assert_tree(
        "placeholder_in_type_arguments",
        Entry::Example,
        concat!(
            "function void f(List<...> xs) {\n",
            "  Map<string, ...> m = {}\n",
            "}\n"
        ),
    );
}
