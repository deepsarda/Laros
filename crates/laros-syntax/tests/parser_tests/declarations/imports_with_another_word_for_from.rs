//! An import with another word where its `from` goes, as in `import x of "pkg"` (Language
//! specification → Modules → Imports: `import = "import" ImportNames "from" string_lit`). It's one
//! error, which writes `from`, and the names and the path stay.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S159},
};

use crate::around::{assert_none, differs};
use crate::reads_as::{assert_reads_as_without, lose};
use crate::{Diag, Entry, assert_parse, at, diag};

const BELOW: &str = "record R { string s }\n";

/// The error at `word`, which stands before the path.
fn no_from(input: &str, word: &str) -> Diag {
    let start = at(input, &format!(" {word} \""), 0).start + 1;
    diag(
        S020 {
            expected: NoteId::Quoted.with(["from"]),
            found: NoteId::Quoted.with([word]),
            fix: NoteId::WriteInstead.with(["from"]),
        },
        start..start + word.len(),
        word,
    )
}

#[test]
fn another_word_for_from_is_one_error_and_the_names_and_the_path_stay() {
    for names in ["x", "{ x }", "{ x, y as z }", "* as x"] {
        for word in ["of", "in", "by", "for", "=", ":"] {
            let input = format!("import {names} {word} \"pkg\"\n{BELOW}");
            assert_reads_as_without(
                |lines| {
                    lose(lines, 0, "IMPORT_DECL import from", "from");
                },
                Entry::File,
                &input,
                &format!("import {names} from \"pkg\"\n{BELOW}"),
                &[word],
                &[no_from(&input, word)],
            );
        }
    }
}

/// "A misspelled keyword … names the keyword" (Statements → Statements of other languages), and the
/// `from` of an import does too.
#[test]
fn a_misspelled_from_is_one_error_that_names_it() {
    let misspelled = |start: usize, word: &str| {
        diag(
            S159 {
                word,
                fix: NoteId::DidYouMeanTheKeyword.with(["from"]),
            },
            start..start + word.len(),
            word,
        )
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
fn the_trees_of_imports_with_another_word_for_from() {
    let input = concat!(
        "import x of \"pkg\"\n",
        "import { y } in \"./y\"\n",
        "record R { string s }\n",
    );
    assert_parse(
        "imports_with_another_word_for_from",
        Entry::File,
        input,
        &[no_from(input, "of"), no_from(input, "in")],
    );
}
