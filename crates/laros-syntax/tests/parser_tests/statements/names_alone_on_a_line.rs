//! A word that starts a declaration or a statement in its own place is a name anywhere else
//! (Language specification → Contextual keywords), so one alone on its line is a value like any
//! other, and takes nothing from the line below: only the next line's own first token could go on
//! from it (Language specification → Lexical structure → Statements and line breaks, rule 2).

use laros_diagnostics::Code;

use crate::{Entry, assert_parse, at, diag};

#[test]
fn a_word_that_starts_a_declaration_takes_no_type_from_the_line_below() {
    for (name, input) in [
        ("ref_above_a_declaration", "x = ref\nref\nnumber y = 2\n"),
        ("mount_above_a_declaration", "mount\nnumber y = 2\n"),
        (
            "cookie_above_a_declaration",
            "cookie\nstring currency = \"a\"\nb()\n",
        ),
        ("type_above_an_assignment", "type\nb = 1\n"),
        ("throw_above_a_call", "if (a) { return }\nthrow\nj()\n"),
    ] {
        assert_parse(name, Entry::Body, input, &[]);
    }
}

/// A `[` isn't one of the tokens that go on from the line above, so it opens a list, and a list
/// isn't a `Target` (Statements → Grammar, `Assignment`).
#[test]
fn an_index_below_its_name_is_a_list_that_nothing_is_assigned_to() {
    let input = "a\n[0] = 1\nb()\n";
    assert_parse(
        "index_below_its_name",
        Entry::Body,
        input,
        &[diag(
            Code::S154,
            at(input, "[0]", 0),
            "[0]",
            "`[0]` can't be assigned to",
            "Assign to a variable, or to a field or an item of one, like `todos[0].done = true`.",
        )],
    );
}

/// "The one token that reads two ways is `-`", after a complete statement: with none above it, it
/// starts a value.
#[test]
fn a_minus_on_a_bodys_first_line_starts_a_value() {
    for (name, entry, input) in [
        ("minus_on_the_first_line", Entry::Body, "\n-b\nend()\n"),
        (
            "minus_on_a_functions_first_line",
            Entry::File,
            "function number f(number b) {\n  -b\n}\n",
        ),
    ] {
        assert_parse(name, entry, input, &[]);
    }
}
