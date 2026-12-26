//! `:=` gives a value in Go and Python, where Laros writes `=`: `a := 1`, "Laros has no `:=`",
//! `number a = 1` (Language specification → Declarations → Scope, the table of types and names
//! written as in another language). Where nothing can be declared, as after `a.b` or `l[0]`, in a
//! lambda's body with no braces and in a setup statement, only a `=` can be meant, and in `config`
//! only a `:`. So `laros fix` writes it.

use laros_diagnostics::{messages::S173, words::Place::Between};

use crate::{Diag, Entry, assert_errors, assert_parse, at, diag, of_word};

/// The error at a `:=` that starts at `start`, where Laros writes a `=`.
fn no_colon_equals(start: usize) -> Diag {
    of_word(":=", Between, start..start + 2).safe("=")
}

/// The error of a setting at a `:=` that starts at `start`: the one that a `=` has there.
fn setting_with_equals(start: usize) -> Diag {
    diag(S173::Setting {}, start..start + 2, ":=").safe(":")
}

#[test]
fn the_trees_of_a_colon_equals_that_gives_a_value() {
    let input = concat!(
        "a.b := 1\n",
        "l[0] := f(1)\n",
        "g(() => c := 2)\n",
        "d = 3\n",
    );
    let expected = [0, 1, 2].map(|nth| no_colon_equals(at(input, ":=", nth).start));
    assert_errors(Entry::Body, input, &expected);

    let input = concat!(
        "app.title := \"x\"\n",
        "config {\n",
        "  name := \"x\"\n",
        "  auth := {\n",
        "    login: \"/login\"\n",
        "  }\n",
        "  port: 1\n",
        "}\n",
        "record R { string s }\n",
    );
    let before_a_block = at(input, ":=", 2);
    let space_too = before_a_block.start - 1..before_a_block.end;
    assert_parse(
        "setup_statement_and_setting_with_a_colon_equals",
        Entry::File,
        input,
        &[
            no_colon_equals(at(input, ":=", 0).start),
            setting_with_equals(at(input, ":=", 1).start),
            diag(
                S173::SettingWithABlock { name: "auth" },
                before_a_block,
                ":=",
            )
            .safe_over(space_too, ""),
        ],
    );
}
