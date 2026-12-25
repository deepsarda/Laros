//! An import's names that stop short (Language specification → Modules → Imports: `ImportNames
//! = identifier | "*" "as" identifier | "{" List1(ImportName) "}"` and `ImportName = (
//! identifier | string_lit ) [ "as" identifier ]`): a `*` with no `as`, and an `as` with no name
//! after it, are one error each, right behind the token before the missing part, and the import
//! reads on to its path.

use laros_diagnostics::{Arg, NoteId, messages::S020};

use crate::declarations::missing_before;
use crate::{Entry, assert_parse, at, diag};

#[test]
fn a_star_with_no_as_is_one_error_behind_the_star() {
    let input = "import * from \"pkg\"\n";
    assert_parse(
        "import_star_with_no_as",
        Entry::File,
        input,
        &[missing_before(input, "`as`", "from", 0)],
    );
}

#[test]
fn an_as_with_no_name_after_it_is_one_error_behind_it() {
    let input = "import { a as } from \"./a\"\n";
    assert_parse(
        "import_as_with_no_name",
        Entry::File,
        input,
        &[missing_before(input, "a name", "}", 0)],
    );
}

/// "An import list names the imported things", so a token that can't start a name is one error,
/// with the text up to the next `,` or the `}` in one error node, and the names around it stay.
#[test]
fn what_cant_start_an_imported_name_is_one_error_and_the_names_around_it_stay() {
    for (name, input, found, fix) in [
        (
            "import_list_with_a_spread",
            "import { ...a, b } from \"x\"\n",
            "...",
            NoteId::AddHere.with([NoteId::AnImportedName]),
        ),
        (
            "import_list_with_an_operator_before_a_name",
            "import { +a } from \"x\"\n",
            "+",
            NoteId::RemoveOrWriteInItsPlace.with([
                NoteId::Quoted.with(["+"]),
                Arg::from(NoteId::AnImportedName),
            ]),
        ),
    ] {
        assert_parse(
            name,
            Entry::File,
            input,
            &[diag(
                S020 {
                    expected: NoteId::AnImportedName,
                    found: NoteId::Quoted.with([found]),
                    fix,
                },
                at(input, found, 0),
                found,
            )],
        );
    }
}
