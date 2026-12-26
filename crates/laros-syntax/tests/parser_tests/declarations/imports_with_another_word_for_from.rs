//! An import with another word where its `from` goes, as in `import x of "pkg"` (Language
//! specification → Modules → Imports: `import = "import" ImportNames "from" string_lit`). It's one
//! error, which writes `from`, and the names and the path stay.

use laros_diagnostics::messages::{S020, S189};

use crate::around::{assert_none, differs};
use crate::{Entry, assert_errors, assert_parse, at, diag};

/// "A misspelled keyword … names the keyword" (Statements → Statements of other languages), and the
/// `from` of an import does too.
#[test]
fn a_misspelled_from_is_one_error_that_names_it() {
    let misspelled = |start: usize, word: &str| {
        diag(
            S189 {
                found: word,
                near: "from",
            },
            start..start + word.len(),
            word,
        )
        .not_safe("from")
    };
    let words = [
        "form", "fro", "frm", "fom", "rom", "frmo", "rfom", "fromm", "From", "FROM",
    ];
    let texts = [
        "import x § \"pkg\"\nrecord R { string s }\n",
        "import { x } § \"./x\"\nrecord R { string s }\n",
        "import { x, y as z } § \"./x\"\nimport { w } from \"./w\"\n",
        "import * as x § \"./x\"\nrecord R { string s }\n",
        "import {\n  x,\n  y,\n} § \"./x\"\nrecord R { string s }\n",
        "import { x }\n  § \"./x\"\nrecord R { string s }\n",
    ];
    let mut wrong = Vec::new();
    for text in texts {
        for word in words {
            wrong.extend(differs((Entry::File, text), word, "from", |start| {
                misspelled(start, word)
            }));
        }
    }
    assert_none(&wrong, texts.len() * words.len());
}

#[test]
fn a_name_like_a_misspelled_from_is_no_error_where_the_name_of_an_import_stands() {
    let input = concat!(
        "import form from \"./a\"\n",
        "import { fro, frm as rom } from \"./b\"\n",
        "import * as fom from \"./c\"\n",
    );
    assert_parse("imports_of_names_like_from", Entry::File, input, &[]);
}

#[test]
fn the_errors_of_imports_with_another_word_for_from() {
    let input = concat!(
        "import x of \"pkg\"\n",
        "import { y } in \"./y\"\n",
        "record R { string s }\n",
    );
    assert_errors(
        Entry::File,
        input,
        &[
            diag(
                S020::Instead {
                    right: "from",
                    wrong: "of",
                },
                at(input, "of", 0),
                "of",
            )
            .safe("from"),
            diag(
                S020::Instead {
                    right: "from",
                    wrong: "in",
                },
                at(input, "in", 0),
                "in",
            )
            .safe("from"),
        ],
    );
}
