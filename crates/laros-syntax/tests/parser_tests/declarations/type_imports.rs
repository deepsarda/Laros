//! TypeScript's imports of types alone. Laros imports a type by its name, like any export
//! (Language specification → Modules → Imports: the grammar has no word between `import` and
//! what's imported, or before a name in the braces), so the word is one error, and the import
//! around it is whole.

use laros_diagnostics::{Arg, NoteId, messages::S156};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The words `written`, where `import {names}` is meant.
fn import_type(input: &str, written: &str, nth: usize, names: &str) -> Diag {
    diag(
        S156 {
            word: written,
            fix: NoteId::WriteOneLike.with([
                Arg::from(NoteId::ImportAlone),
                Arg::from(format!("import {names} from \"…\"")),
            ]),
        },
        at(input, written, nth),
        written,
    )
}

#[test]
fn a_type_word_after_import_is_one_error_and_the_import_is_whole() {
    let input = concat!(
        "import type { A, B as Bee } from \"./b\"\n",
        "import type Chart from \"chart.js\"\n",
        "import type * as d3 from \"d3\"\n",
        "import typeof Maps from \"maps\"\n",
        "record R { string a }\n",
    );
    let checked = assert_parse(
        "type_word_after_import",
        Entry::File,
        input,
        &[
            import_type(input, "import type", 0, "{ A, B as Bee }"),
            import_type(input, "import type", 1, "Chart"),
            import_type(input, "import type", 2, "* as d3"),
            import_type(input, "import typeof", 0, "Maps"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 4);
}

#[test]
fn a_type_word_before_a_name_in_the_braces_is_one_error_and_every_name_stays() {
    let input = concat!(
        "import { type A, B,\n  type C as See } from \"./b\"\n",
        "import {\n  D,\n  type E,\n} from \"./c\"\n",
        "record R { string a }\n",
    );
    let type_before = |nth: usize, name: &str| {
        diag(
            S156 {
                word: "type",
                fix: NoteId::WriteOneLike.with([
                    Arg::from(NoteId::TheNameAlone),
                    Arg::from(format!("{{ {name} }}")),
                ]),
            },
            at(input, "type", nth),
            "type",
        )
    };
    let checked = assert_parse(
        "type_word_in_an_import_list",
        Entry::File,
        input,
        &[
            type_before(0, "A"),
            type_before(1, "C"),
            type_before(2, "E"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::IMPORT_SPEC), 5);
}

/// `type` is a name wherever no other name follows it: an export's, or one of your choosing.
#[test]
fn an_export_named_type_is_imported_like_any_other() {
    let checked = assert_parse(
        "imports_named_type",
        Entry::File,
        concat!(
            "import type from \"some-package\"\n",
            "import { type } from \"./b\"\n",
            "import { type as kind, kind as type } from \"./c\"\n",
            "import * as type from \"d3\"\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 4);
}
