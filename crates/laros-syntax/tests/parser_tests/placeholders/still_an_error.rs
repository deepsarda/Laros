//! Where a placeholder is an error in an example too: the places code isn't left out, and an
//! item's line another item already stands on. And what a file's parse says of one where only a
//! constant, an entry or a parameter could stand.

use laros_diagnostics::Code;

use super::InAFile::{Expected, Value};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Asserts that `input`'s complete diagnostics are `expected` as an example and as a file, and
/// snapshots its tree.
fn assert_an_error_everywhere(name: &str, input: &str, expected: &[Diag]) {
    assert_parse(name, Entry::Example, input, expected);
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
        "placeholder_in_a_case_pattern",
        input,
        &[Expected("a pattern").diag(at(input, "...", 0), "...")],
    );
}

#[test]
fn an_imported_name() {
    let input = concat!(
        "import { ... } from \"./x\"\n",
        "import { a, ... } from \"./y\"\n",
    );
    assert_an_error_everywhere(
        "placeholder_in_an_import_list",
        input,
        &[
            Expected("an imported name").diag(at(input, "...", 0), "..."),
            Expected("an imported name").diag(at(input, "...", 1), "..."),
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
        "placeholder_in_type_arguments",
        input,
        &[
            Expected("a type").diag(at(input, "...", 0), "..."),
            diag(
                Code::S073,
                at(input, "...", 1),
                "...",
                "`...` isn't a type: at the start of a statement, `Map <` opens type arguments, never a comparison",
                "Write the comparison where its value is used: after `=`, in a condition, or as an argument.",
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
    let not_ended = |nth: usize, item: &str| {
        diag(
            Code::S067,
            at(input, "...", nth),
            "...",
            &format!(
                "`...` starts another {item} on this line, and nothing ends the one before it: a line break or a `;` does"
            ),
            "Put `...` on a line of its own, or write `;` before it.",
        )
    };
    assert_parse(
        "placeholders_on_another_items_line",
        Entry::Example,
        input,
        &[
            not_ended(0, "statement"),
            not_ended(1, "arm"),
            not_ended(2, "declaration"),
        ],
    );
}

/// `...` before the last value of a `@{ }` is the one mistake: it isn't Laros. That it's no
/// constant either (S092, "holds constants and then its value") would be a second message for
/// it. In an example it's code left out.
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
