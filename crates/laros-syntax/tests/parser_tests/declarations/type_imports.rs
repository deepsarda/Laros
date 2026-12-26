//! TypeScript's imports of types alone. Laros imports a type by its name, like any export
//! (Language specification → Modules → Imports: the grammar has no word between `import` and
//! what's imported, or before a name in the braces), so the word is one error, and the import
//! around it is whole.

use laros_diagnostics::words::Place;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, of_word};

#[test]
fn a_type_word_after_import_is_one_error_and_the_import_is_whole() {
    let input = concat!(
        "import type { A, B as Bee } from \"./b\"\n",
        "import type Chart from \"chart.js\"\n",
        "import type * as d3 from \"d3\"\n",
        "record R { string a }\n",
    );
    let checked = assert_parse(
        "type_word_after_import",
        Entry::File,
        input,
        &[0, 1, 2].map(|nth| of_word("import type", Place::Import, at(input, "import type", nth))),
    );
    assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 3);
}

#[test]
fn a_type_word_before_a_name_in_the_braces_is_one_error_and_every_name_stays() {
    let input = concat!(
        "import { type A, B,\n  type C as See } from \"./b\"\n",
        "import {\n  D,\n  type E,\n} from \"./c\"\n",
        "record R { string a }\n",
    );
    let type_before = |nth| -> Diag {
        let word = at(input, "type", nth);
        // The blank behind it goes too.
        of_word("type", Place::Import, word.clone()).safe_over(word.start..word.end + 1, "")
    };
    let checked = assert_parse(
        "type_word_in_an_import_list",
        Entry::File,
        input,
        &[0, 1, 2].map(type_before),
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
