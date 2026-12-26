//! An import with a part missing or misplaced (Language specification → Modules → Imports:
//! `ImportDecl = "import" ( ImportNames "from" string_lit | string_lit )`). It's one error where
//! the part goes, right behind the token before it, whatever else the import has is still read, and it
//! ends with its line, so the declaration below it stays.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S065, S095},
};

use crate::reads_as::assert_reads_as;
use crate::{Entry, assert_errors, assert_parse, assert_tree, at, behind, diag, one_error_on};

#[test]
fn an_import_with_a_part_missing_is_one_error_and_the_declaration_below_stays() {
    for (name, import) in [
        ("import_with_no_from", "import { a }"),
        ("import_with_no_path", "import { a } from"),
        ("import_with_no_names", "import from \"./a\""),
        ("import_of_empty_braces", "import { } from \"./a\""),
        ("import_with_a_path_and_no_from", "import { a } \"./a\""),
        (
            "import_of_a_whole_module_with_no_as",
            "import * a from \"./a\"",
        ),
        (
            "import_of_a_whole_module_as_a_string",
            "import * as \"a\" from \"./a\"",
        ),
        (
            "import_list_with_no_comma",
            "import { a b, c } from \"./a\"",
        ),
        (
            "import_list_with_no_comma_before_a_string",
            "import { a \"b\" as c } from \"./a\"",
        ),
    ] {
        let input = format!("{import}\nrecord R {{ string s }}\n");
        assert_tree(name, Entry::File, &input);
        one_error_on(1, Entry::File, &input);
    }
}

/// "A broken statement resumes at the next line that can start one" (Compiler → 10. The front end →
/// The parser → Recovery, item 3), so a declaration's word on a line of its own isn't the name.
#[test]
fn an_import_with_nothing_after_it_is_one_error_and_the_declaration_below_stays() {
    for (name, below) in [
        ("import_above_a_constant", "number n = 1"),
        ("import_above_a_record", "record R { string s }"),
        ("import_above_an_import", "import { a } from \"./a\""),
    ] {
        let input = format!("import\n{below}\n");
        assert_parse(
            name,
            Entry::File,
            &input,
            &[diag(
                S065::Value {
                    sign: "import",
                    what: NoteId::MissingName,
                },
                behind(&input, "import", 0),
                "",
            )],
        );
    }
}

#[test]
fn a_brace_the_file_ends_in_is_the_imports_one_error() {
    for input in ["import { ", "import { a", "import {\n  a,\n"] {
        assert_errors(
            Entry::File,
            input,
            &[diag(
                S021::Bracket {
                    open: "{",
                    close: "}",
                },
                at(input, "{", 0),
                "{",
            )],
        );
    }
}

/// A name of a package's object starts a setup statement, though a declaration's word has the same
/// name.
#[test]
fn an_import_with_nothing_after_it_is_one_error_and_the_setup_statement_below_stays() {
    let input = "import\npage.title = \"x\"\nrecord R { string s }\n";
    assert_parse(
        "import_above_a_setup_statement",
        Entry::File,
        input,
        &[diag(
            S065::Value {
                sign: "import",
                what: NoteId::MissingName,
            },
            behind(input, "import", 0),
            "",
        )],
    );
}

/// The names, the `from` and the path are all there, so the brace is what's missing: `from` right
/// before a string is no name of the list.
#[test]
fn a_brace_left_open_before_the_from_is_one_error_and_the_import_is_whole() {
    for (input, meant) in [
        (
            "import { a, b from \"./b\"\nimport { c } from \"./c\"\n",
            "import { a, b } from \"./b\"\nimport { c } from \"./c\"\n",
        ),
        (
            "import {\n  a,\n  b as c,\nfrom \"./b\"\nrecord R { string s }\n",
            "import {\n  a,\n  b as c,\n} from \"./b\"\nrecord R { string s }\n",
        ),
        (
            "import {\n  a,\n  b from \"./b\"\nrecord R { string s }\n",
            "import {\n  a,\n  b } from \"./b\"\nrecord R { string s }\n",
        ),
        (
            "import { a, b as from from \"./b\"\nrecord R { string s }\n",
            "import { a, b as from } from \"./b\"\nrecord R { string s }\n",
        ),
    ] {
        assert_reads_as(
            Entry::File,
            input,
            meant,
            &[],
            &[one_error_on(1, Entry::File, input)],
        );
    }
}

/// `[ "as" identifier ]`: `from` may be the name, so what follows it tells. Before a string it's the
/// import's own `from`, and the name after `as` is missing.
#[test]
fn an_as_with_no_name_before_the_from_is_one_error() {
    for import in [
        "import * as from \"./b\"",
        "import { a, b as } from \"./b\"",
    ] {
        let input = format!("{import}\nrecord R {{ string s }}\n");
        // The `from` stands where the name goes.
        let error = if import.contains('}') {
            diag(
                S065::Value {
                    sign: "as",
                    what: NoteId::MissingName,
                },
                behind(&input, "as", 0),
                "",
            )
        } else {
            diag(S020::NameForEverything {}, behind(&input, "as", 0), "")
        };
        assert_errors(Entry::File, &input, &[error]);
    }
}

/// The brace and the name are two things to write, so they're two errors, on a line each.
#[test]
fn a_brace_left_open_above_an_as_with_no_name_is_two_errors() {
    let input = "import {\n  a, b as from \"./b\"\nrecord R { string s }\n";
    assert_errors(
        Entry::File,
        input,
        &[
            diag(
                S021::Bracket {
                    open: "{",
                    close: "}",
                },
                at(input, "{", 0),
                "{",
            )
            .safe_over(behind(input, "as", 0), " }"),
            diag(
                S065::Value {
                    sign: "as",
                    what: NoteId::MissingName,
                },
                behind(input, "as", 0),
                "",
            ),
        ],
    );
}

#[test]
fn from_is_a_name_like_any_other_in_an_import() {
    let input = concat!(
        "import from from \"./a\"\n",
        "import * as from from \"./b\"\n",
        "import { from, a as from } from \"./c\"\n",
    );
    assert_parse("import_of_names_that_are_from", Entry::File, input, &[]);
}

/// `from"./a"` is how a tagged string is written (Lexical structure → Tagged strings), and the
/// `from` is plainly meant.
#[test]
fn a_from_that_touches_its_path_is_one_error_beside_or_below_a_keyword_as_a_name() {
    let input = concat!(
        "import { a } from\"./a\"\n",
        "import if from\"./b\"\n",
        "import {\n  if\n} from\"./c\"\n",
        "record R { string s }\n",
    );
    let touching = |written: &str| {
        diag(
            S020::WithAdvice {
                expected: NoteId::Quoted.with(["from"]),
                found: NoteId::Quoted.with([written]),
                fix: NoteId::SpaceBeforeString.with(["from"]),
            },
            at(input, written, 0),
            written,
        )
    };
    let keyword = |nth| diag(S095 { name: "if" }, at(input, "if", nth), "if");
    let [a, b, c] = ["from\"./a\"", "from\"./b\"", "from\"./c\""].map(touching);
    let checked = assert_parse(
        "import_from_touching_its_path",
        Entry::File,
        input,
        &[a.clone(), keyword(0), keyword(1), c.clone()],
    );
    assert_eq!(checked.found, [a, keyword(0), b, keyword(1), c]);
}
