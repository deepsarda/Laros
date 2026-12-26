//! An import's names that stop short (Language specification → Modules → Imports: `ImportNames
//! = identifier | "*" "as" identifier | "{" List1(ImportName) "}"` and `ImportName = (
//! identifier | string_lit ) [ "as" identifier ]`): a `*` with no `as`, and an `as` with no name
//! after it, are one error each, right behind the token before the missing part, and the import
//! reads on to its path.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S065},
};

use crate::{Entry, assert_errors, assert_parse, at, behind, diag};

#[test]
fn a_star_with_no_as_is_one_error_behind_the_star() {
    let input = "import * from \"pkg\"\n";
    assert_errors(
        Entry::File,
        input,
        &[diag(S020::NameForEverything {}, behind(input, "*", 0), "")],
    );
}

#[test]
fn an_as_with_no_name_after_it_is_one_error_behind_it() {
    let input = "import { a as } from \"./a\"\n";
    assert_errors(
        Entry::File,
        input,
        &[diag(
            S065::Value {
                sign: "as",
                what: NoteId::MissingName,
            },
            behind(input, "as", 0),
            "",
        )],
    );
}

/// "An import list names the imported things", so a token that can't start a name is one error,
/// with the text up to the next `,` or the `}` in one error node, and the names around it stay.
#[test]
fn what_cant_start_an_imported_name_is_one_error_and_the_names_around_it_stay() {
    for (name, input, found) in [
        (
            "import_list_with_a_spread",
            "import { ...a, b } from \"x\"\n",
            "...",
        ),
        (
            "import_list_with_an_operator_before_a_name",
            "import { +a } from \"x\"\n",
            "+",
        ),
    ] {
        assert_parse(
            name,
            Entry::File,
            input,
            &[diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([found]),
                },
                at(input, found, 0),
                found,
            )],
        );
    }
}
