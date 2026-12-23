//! A list of names after `export`, as TypeScript shares names it declares elsewhere: `export { a }`,
//! `export { a } from "./b"` and `export * from "./b"`. `export` stands before the declaration it
//! shares (Language specification → Declarations → The order of parts), and "there are no
//! re-exports" (Compiler → 10. The front end → Name resolution → Imports). The whole of it, with its braces
//! and its path, is one mistake, so it's one error, and the declaration below it stays.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error over `start`, the first time it's written: `export` and the bracket or the star
/// after it.
fn no_list(input: &str, start: &str) -> Diag {
    let written = if start == "export *" {
        "export *"
    } else {
        "export { … }"
    };
    no_export(input, start, written)
}

/// The error over `start`, the first time it's written, whose message shows it as `written`.
fn no_export(input: &str, start: &str, written: &str) -> Diag {
    diag(
        Code::S156,
        at(input, start, 0),
        start,
        &format!("Laros has no `{written}`"),
        "Write `export` where each name is declared, like export string title = \"Home\".",
    )
}

#[test]
fn a_list_of_names_or_a_star_after_export_is_one_error_and_what_stands_below_stays() {
    for (name, export, start) in [
        (
            "export_of_names_from_a_file",
            "export { a, b } from \"./b\"",
            "export {",
        ),
        (
            "export_of_everything_from_a_file",
            "export * from \"./b\"",
            "export *",
        ),
        (
            "export_of_a_whole_file_under_a_name",
            "export * as b from \"./b\"",
            "export *",
        ),
        (
            "export_of_names_of_this_file",
            "export { a, b as c };",
            "export {",
        ),
        (
            "export_of_names_over_lines",
            "export {\n  a,\n  b as c,\n} from \"./b\"",
            "export {",
        ),
    ] {
        let input = format!("{export}\nrecord R {{ string s }}\n");
        let checked = assert_parse(name, Entry::File, &input, &[no_list(&input, start)]);
        assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 0, "{input}");
    }
}

/// The brace never closed is part of the one mistake: nothing after `export {` can be right.
#[test]
fn a_list_left_open_after_export_is_the_same_one_error() {
    for (name, export) in [
        (
            "export_of_names_left_open_before_the_from",
            "export {\n  a,\n  b\nfrom \"./b\"",
        ),
        (
            "export_of_names_left_open_on_one_line",
            "export { a, b from \"./b\"",
        ),
        ("export_of_names_left_open_at_a_comma", "export {\n  a,"),
    ] {
        let input = format!("{export}\nrecord R {{ string s }}\nnumber n = 1\n");
        let checked = assert_parse(name, Entry::File, &input, &[no_list(&input, "export {")]);
        assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1, "{input}");
    }
}

/// It declares nothing, so an import below it still stands above every declaration.
#[test]
fn an_import_below_a_list_after_export_has_no_error() {
    let input = concat!(
        "import { a } from \"./a\"\n",
        "export * from \"./b\"\n",
        "export { a }\n",
        "import { d } from \"./d\"\n",
        "export record R { string s }\n",
    );
    let checked = assert_parse(
        "import_below_lists_after_export",
        Entry::File,
        input,
        &[no_list(input, "export *"), no_list(input, "export {")],
    );
    assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 2);
}

/// TypeScript's `export type { A }` shares types alone, and `export a from "./b"` is the form with
/// one name. Neither shares a declaration, so each is the same mistake over the words it starts
/// with.
#[test]
fn a_list_of_types_or_one_name_from_a_file_after_export_is_the_same_one_error() {
    for (export, start) in [
        ("export type { A, B as C } from \"./b\"", "export type"),
        ("export type { A }", "export type"),
        ("export a from \"./b\"", "export a from"),
    ] {
        let input = format!("{export}\nrecord R {{ string s }}\n");
        assert_reads_as(
            Entry::File,
            &input,
            "record R { string s }\n",
            &[export],
            &[no_export(&input, start, start)],
        );
    }
}
