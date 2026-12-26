//! An import with one bracket or word too many or too few, or with its path or a name written as
//! another language writes it (Language specification → Modules → Imports: `ImportNames = identifier
//! | "*" "as" identifier | "{" List1(ImportName) "}"`). It's one error, and the names and the path
//! that can be read stay, as does the declaration below.

use laros_diagnostics::words::Place;
use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S065},
};

use crate::reads_as::{assert_goes_on, assert_reads_as};
use crate::{Diag, Entry, assert_errors, assert_parse, at, behind, diag, of_word};

const BELOW: &str = "record R { string s }\n";

/// The brace that's missing is part of the names' list, so the names are still read.
#[test]
fn a_missing_brace_is_one_error_and_the_names_and_the_path_stay() {
    fn left_open(input: &str) -> Diag {
        diag(
            S021::Bracket {
                open: "{",
                close: "}",
            },
            at(input, "{", 0),
            "{",
        )
        .safe_over(behind(input, ",", 0), " }")
    }
    fn never_opened(input: &str) -> Diag {
        diag(
            S020::Bracket {
                missing: "{",
                place: NoteId::AfterWord.with(["import"]),
            },
            behind(input, "import", 0),
            "",
        )
        .safe(" {")
    }
    for (broken, meant, error) in [
        (
            "import { a, from \"./a\"\n",
            "import { a } from \"./a\"\n",
            left_open as fn(&str) -> Diag,
        ),
        (
            "import a } from \"./a\"\n",
            "import { a } from \"./a\"\n",
            never_opened,
        ),
        (
            "import a, b } from \"./a\"\n",
            "import { a, b } from \"./a\"\n",
            never_opened,
        ),
    ] {
        let input = format!("{broken}{BELOW}");
        assert_reads_as(
            Entry::File,
            &input,
            &format!("{meant}{BELOW}"),
            &[],
            &[error(&input)],
        );
    }
}

/// `type` is a word TypeScript writes there, and the `{` left out after it is a second mistake, which
/// has the error of the test above. A line shows the earliest (docs/errors.md → One error for a line).
#[test]
fn an_import_of_types_with_no_brace_is_the_error_of_its_type_and_the_names_stay() {
    let input = format!("import type A, B }} from \"./a\"\n{BELOW}");
    assert_reads_as(
        Entry::File,
        &input,
        &format!("import {{ A, B }} from \"./a\"\n{BELOW}"),
        &["type"],
        &[of_word(
            "import type",
            Place::Import,
            at(&input, "import type", 0),
        )],
    );
}

/// A file of one's own has no default export, so the name beside the braces only lacks its own.
#[test]
fn a_name_beside_the_braces_is_one_error_at_the_name() {
    let input = format!("import a, {{ b }} from \"./a\"\n{BELOW}");
    assert_parse(
        "import_of_a_name_and_braces",
        Entry::File,
        &input,
        &[Diag {
            text: "a".to_owned(),
            ..of_word("import X from", Place::Import, at(&input, "a", 0))
        }],
    );
}

#[test]
fn a_name_in_quotes_or_parentheses_is_one_error_and_the_other_names_stay() {
    let input = concat!(
        "import { \"a-b\", c } from \"./a\"\n",
        "import {\n",
        "  d,\n",
        "  (e),\n",
        "  f,\n",
        "} from \"./b\"\n",
        "record R { string s }\n",
    );
    assert_parse(
        "import_names_with_a_slip",
        Entry::File,
        input,
        &[
            diag(
                S020::Word {
                    word: "as",
                    place: NoteId::AfterThisText,
                },
                behind(input, "\"", 1),
                "",
            ),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with(["("]),
                },
                at(input, "(", 0),
                "(",
            ),
        ],
    );
}

#[test]
fn a_path_with_no_quotes_is_one_error_and_the_names_stay() {
    let input = concat!(
        "import { a } from ./a\n",
        "import b from ./b\n",
        "record R { string s }\n",
    );
    let path = |written: &str| {
        diag(
            S020::WithAdvice {
                expected: NoteId::AModulePath,
                found: NoteId::Quoted.with([written]),
                fix: NoteId::WriteInstead.with([format!("\"{written}\"")]),
            },
            at(input, written, 0),
            written,
        )
    };
    assert_parse(
        "import_paths_with_no_quotes",
        Entry::File,
        input,
        &[path("./a"), path("./b")],
    );
}

/// Without its `as`, the word after the `*` is the name.
#[test]
fn a_whole_module_imported_with_no_as_is_one_error_and_the_line_ends_the_import() {
    let input = concat!(
        "import * from ./a\n",
        "import * form \"./a\"\n",
        "record R { string s }\n",
    );
    assert_parse(
        "imports_of_a_whole_module_with_no_as",
        Entry::File,
        input,
        &[
            diag(
                S020::Word {
                    word: "as",
                    place: NoteId::Here,
                },
                behind(input, "*", 0),
                "",
            )
            .safe(" as"),
            diag(
                S020::Word {
                    word: "as",
                    place: NoteId::Here,
                },
                behind(input, "*", 1),
                "",
            )
            .safe(" as"),
        ],
    );
}

/// Each of the two is an import of its own, with the one word it lacks. The first one's path and the second
/// `import` share a line, which is a third mistake, but each line shows its first.
#[test]
fn two_imports_with_no_from_and_no_line_break_between_them_are_one_error_each() {
    let input = "import { a } \"./a\" import {\n  b\n} \"./b\"\nrecord R { string s }\n";
    assert_errors(
        Entry::File,
        input,
        &[
            diag(
                S020::Word {
                    word: "from",
                    place: NoteId::Here,
                },
                behind(input, "}", 0),
                "",
            )
            .safe(" from"),
            diag(
                S020::Word {
                    word: "from",
                    place: NoteId::Here,
                },
                behind(input, "}", 1),
                "",
            )
            .safe(" from"),
        ],
    );
}

/// A declaration's word below a lone `import` starts the declaration when it reads as one, and a
/// name that's such a word is imported as any other.
#[test]
fn a_declarations_word_below_import_is_its_name_only_where_no_declaration_starts() {
    let input = "import\ntest \"adds\" { assert a }\nrecord R { string s }\n";
    assert_errors(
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
    assert_goes_on(Entry::File, "import", "page from \"./a\"");

    let input = "import\npage";
    assert_errors(
        Entry::File,
        input,
        &[diag(S020::Path {}, behind(input, "page", 0), "")],
    );
}
