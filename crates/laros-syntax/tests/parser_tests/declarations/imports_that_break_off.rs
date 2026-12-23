//! An import with a part missing or misplaced (Language specification → Modules → Imports:
//! `ImportDecl = "import" ( ImportNames "from" string_lit | string_lit )`). It's one error where
//! the part goes, whatever else the import has is still read, and it ends with its line, so the
//! declaration below it stays.

use laros_diagnostics::Code;

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `found`, the `nth` time it's written, where `item` goes.
fn missing(input: &str, item: &str, found: &str, nth: usize) -> Diag {
    diag(
        Code::S020,
        at(input, found, nth),
        found,
        &format!("expected {item}, found `{found}`"),
        &format!("Add {item} here."),
    )
}

/// The same at the end of `input`.
fn missing_at_the_end(input: &str, item: &str) -> Diag {
    diag(
        Code::S020,
        input.len()..input.len(),
        "",
        &format!("expected {item}, found end of file"),
        &format!("Add {item} here."),
    )
}

const NAME: &str = "an imported name";
const PATH: &str = "a module path string";

#[test]
fn an_import_with_a_part_missing_is_one_error_and_the_declaration_below_stays() {
    for (name, import, item, found) in [
        ("import_with_no_from", "import { a }", "`from`", "record"),
        ("import_with_no_path", "import { a } from", PATH, "record"),
        ("import_with_no_names", "import from \"./a\"", NAME, "from"),
        (
            "import_of_empty_braces",
            "import { } from \"./a\"",
            NAME,
            "}",
        ),
        (
            "import_with_a_path_and_no_from",
            "import { a } \"./a\"",
            "`from`",
            "\"",
        ),
        (
            "import_of_a_whole_module_with_no_as",
            "import * a from \"./a\"",
            "`as`",
            "a",
        ),
        (
            "import_of_a_whole_module_as_a_string",
            "import * as \"a\" from \"./a\"",
            "a name",
            "\"",
        ),
        (
            "import_list_with_no_comma",
            "import { a b, c } from \"./a\"",
            "`,` or `}`",
            "b",
        ),
        (
            "import_list_with_no_comma_before_a_string",
            "import { a \"b\" as c } from \"./a\"",
            "`,` or `}`",
            "\"",
        ),
    ] {
        let input = format!("{import}\nrecord R {{ string s }}\n");
        assert_parse(
            name,
            Entry::File,
            &input,
            &[missing(&input, item, found, 0)],
        );
    }
}

/// "A broken statement resumes at the next line that can start one" (Compiler → 10. The front end →
/// The parser → Recovery, item 3), so a declaration's word on a line of its own isn't the name.
#[test]
fn an_import_with_nothing_after_it_is_one_error_and_the_declaration_below_stays() {
    for (name, below, found) in [
        ("import_above_a_constant", "number n = 1", "number"),
        ("import_above_a_record", "record R { string s }", "record"),
        (
            "import_above_an_import",
            "import { a } from \"./a\"",
            "import",
        ),
    ] {
        let input = format!("import\n{below}\n");
        let nth = usize::from(found == "import");
        assert_parse(
            name,
            Entry::File,
            &input,
            &[missing(&input, NAME, found, nth)],
        );
    }
}

#[test]
fn an_import_the_file_ends_in_is_one_error_there() {
    for (name, input, item) in [
        ("import_at_the_end", "import ", NAME),
        ("import_names_at_the_end", "import { a } ", "`from`"),
        ("import_from_at_the_end", "import { a } from ", PATH),
        ("import_star_at_the_end", "import * ", "`as`"),
        ("import_as_at_the_end", "import * as ", "a name"),
    ] {
        assert_parse(name, Entry::File, input, &[missing_at_the_end(input, item)]);
    }
}

fn brace_left_open(input: &str) -> Diag {
    diag(
        Code::S021,
        at(input, "{", 0),
        "{",
        "this `{` is never closed",
        "Close it with `}`.",
    )
}

#[test]
fn a_brace_the_file_ends_in_is_the_imports_one_error() {
    for (name, input) in [
        ("import_brace_at_the_end", "import { "),
        ("import_brace_and_a_name_at_the_end", "import { a"),
        ("import_brace_and_a_comma_at_the_end", "import {\n  a,\n"),
    ] {
        assert_parse(name, Entry::File, input, &[brace_left_open(input)]);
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
        &[missing(input, NAME, "page", 0)],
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
        assert_reads_as(Entry::File, input, meant, &[], &[brace_left_open(input)]);
    }
}

/// The `}` stands after the path in place of before the `from`: one slip, so one error, and the
/// import has all its parts.
#[test]
fn a_closing_brace_after_the_path_is_one_error_and_the_import_is_whole() {
    for (input, meant) in [
        (
            "import { a, b from \"./b\" }\nrecord R { string s }\n",
            "import { a, b } from \"./b\"\nrecord R { string s }\n",
        ),
        (
            "import {\n  a,\n  b from \"./b\"\n}\nimport { c } from \"./c\"\n",
            "import {\n  a,\n  b } from \"./b\"\nimport { c } from \"./c\"\n",
        ),
    ] {
        assert_reads_as(Entry::File, input, meant, &["}"], &[brace_left_open(input)]);
    }
}

/// `[ "as" identifier ]`: `from` may be the name, so what follows it tells. Before a string it's the
/// import's own `from`, and the name after `as` is missing.
#[test]
fn an_as_with_no_name_before_the_from_is_one_error_at_the_from() {
    for (name, import) in [
        ("import_star_as_no_name", "import * as from \"./b\""),
        ("import_as_no_name", "import { a, b as } from \"./b\""),
    ] {
        let input = format!("{import}\nrecord R {{ string s }}\n");
        let found = if import.contains('}') { "}" } else { "from" };
        assert_parse(
            name,
            Entry::File,
            &input,
            &[missing(&input, "a name", found, 0)],
        );
    }
}

/// The brace and the name are two things to write, so they're two errors.
#[test]
fn a_brace_left_open_after_an_as_with_no_name_is_two_errors() {
    let input = "import { a, b as from \"./b\"\nrecord R { string s }\n";
    assert_parse(
        "import_brace_and_as_with_no_name",
        Entry::File,
        input,
        &[brace_left_open(input), missing(input, "a name", "from", 0)],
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
fn a_from_that_touches_its_path_is_one_error_beside_a_keyword_as_a_name() {
    let input = "import { a } from\"./a\"\nimport if from\"./b\"\nrecord R { string s }\n";
    let touching = |written: &str| {
        diag(
            Code::S020,
            at(input, written, 0),
            written,
            &format!("expected `from`, found `{written}`"),
            "Put a space after `from`: a name that touches a string tags it.",
        )
    };
    assert_parse(
        "import_from_touching_its_path",
        Entry::File,
        input,
        &[
            touching("from\"./a\""),
            diag(
                Code::S095,
                at(input, "if", 0),
                "if",
                "`if` is a keyword of the language, so it can't be a name",
                "Choose another name.",
            ),
            touching("from\"./b\""),
        ],
    );
}
