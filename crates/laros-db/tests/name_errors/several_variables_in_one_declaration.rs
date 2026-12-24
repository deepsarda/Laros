//! In `let a = 1, b = 2` "every name counts as declared" (Language specification → Declarations →
//! The order of parts). So the one error is the only one, however the names are used, and a name
//! that nothing declares is reported as ever, also in a value there.

use laros_diagnostics::Code;

use crate::{Expected, assert_declares, assert_errors, error, unknown};

const PATH: &str = "lib/a.lr";

/// What's written after the word, the declarations in Laros, whose `¤` is `mut ` where the word
/// leaves a variable that changes, and uses of the names.
const SEVERAL: [(&str, &str, &str); 6] = [
    (
        "first = 1, second = 2",
        "`¤number first = 1` and `¤number second = 2`",
        "«first», «second»",
    ),
    (
        "first = 1, second = 2, third = 3, fourth = 4",
        "`¤number first = 1`, `¤number second = 2`, `¤number third = 3` and `¤number fourth = 4`",
        "«second», «third», «fourth»",
    ),
    (
        "first, second",
        "`¤… first = …` and `¤… second = …`",
        "«first», «second»",
    ),
    (
        "first: number, second: string = \"b\"",
        "`¤number first = 0` and `¤string second = \"b\"`",
        "«first», «second»",
    ),
    // The advice writes `null` for it, so it's no error of its own.
    (
        "first = undefined, second = 2",
        "`¤…? first = null` and `¤number second = 2`",
        "«first», «second»",
    ),
    // A later value may read an earlier name.
    (
        "first = 1, second = first",
        "`¤number first = 1` and `¤… second = first`",
        "«first», «second»",
    ),
];

/// The error over the whole declaration.
fn for_each(word: &str, written: &str) -> Expected {
    error(
        Code::S156,
        &format!("Laros has no `{word}`"),
        &format!("Write a declaration for each: {written}."),
    )
}

/// Asserts the one error of each row in the `§` of `text`, with its names used in the `¤`, and that
/// they're known by it alone.
#[track_caller]
fn assert_declared(text: &str, changes: bool) {
    for word in ["const", "let", "var"] {
        let mutable = if changes && word != "const" {
            "mut "
        } else {
            ""
        };
        for (rest, written, uses) in SEVERAL {
            let expected = [
                for_each(word, &written.replace('¤', mutable)),
                unknown("wrong1", None),
            ];
            let declaration = format!("«{word} {rest}»");
            assert_declares((PATH, text), (&declaration, ""), uses, &expected);
        }
    }
}

#[test]
fn every_one_of_several_variables_is_declared_in_a_body() {
    for text in [
        "function void go() {\n  §\n  log.info(¤, «wrong1»)\n}\n",
        "function void f(() => void g) { g() }\nfunction void go() {\n  f(() => {\n    §\n    log.info(¤, «wrong1»)\n  })\n}\n",
    ] {
        assert_declared(text, true);
    }
}

/// A file's own constants never change.
#[test]
fn every_one_of_several_variables_is_declared_for_the_whole_file() {
    assert_declared("§\nfunction void go() { log.info(¤, «wrong1») }\n", false);
}

#[test]
fn an_unknown_name_in_the_value_of_one_of_several_variables_is_reported() {
    let text =
        "function void go() {\n  «let first = «wrong1», second = first»\n  log.info(second)\n}\n";
    assert_errors(
        &[(PATH, text)],
        &[
            for_each("let", "`mut … first = wrong1` and `mut … second = first`"),
            unknown("wrong1", None),
        ],
    );
}
