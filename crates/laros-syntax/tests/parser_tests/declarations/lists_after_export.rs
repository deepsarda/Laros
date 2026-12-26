//! A list of names after `export`, as TypeScript shares names it declares elsewhere: `export { a }`,
//! `export { a } from "./b"` and `export * from "./b"`. "Nothing: an import names the file that declares
//! what it takes. In a server, client or worker file, `export` where each name is declared" (Language
//! specification → Declarations → The order of parts), and "there are no re-exports" (Compiler → 10. The
//! front end → Name resolution → Imports). It's one mistake, so it's one error, from the `export` up to the
//! path, and the declaration below it stays.

use laros_diagnostics::words::Place;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, at, of_word};

/// The error over `written`, from the `export` on up to the file that the names come from.
fn no_list(input: &str, written: &str) -> Diag {
    let word = if written.starts_with("export *") {
        "export * from"
    } else {
        "export { … }"
    };
    Diag {
        text: written.to_owned(),
        ..of_word(word, Place::Declaration, at(input, written, 0))
    }
}

#[test]
fn a_list_of_names_or_a_star_after_export_is_one_error_and_what_stands_below_stays() {
    for (export, words) in [
        ("export { a, b } from \"./b\"", "export { a, b } from"),
        ("export * from \"./b\"", "export * from"),
        ("export * as b from \"./b\"", "export * as b from"),
        ("export { a, b as c };", "export { a, b as c }"),
        // The types alone, in TypeScript.
        (
            "export type { A, B as C } from \"./b\"",
            "export type { A, B as C } from",
        ),
        ("export type { A }", "export type { A }"),
        (
            "export {\n  a,\n  b as c,\n} from \"./b\"",
            "export {\n  a,\n  b as c,\n} from",
        ),
    ] {
        let input = format!("{export}\nrecord R {{ string s }}\n");
        let expected = [no_list(&input, words)];
        let checked = assert_errors(Entry::File, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 0, "{input}");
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
    let expected = [
        no_list(input, "export * from"),
        no_list(input, "export { a }"),
    ];
    let name = "import_below_lists_after_export";
    let checked = assert_parse(name, Entry::File, input, &expected);
    assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 2);
}
