//! What an automatic edit writes right beside other code: "**An edit never joins the code beside it.**
//! Where the first or last character it writes, or the characters it leaves side by side, would become one
//! word or one operator with their neighbour, it writes a space between them […] Apart from that, the
//! spacing stays the writer's" (Compiler → 12. Diagnostics → What a diagnostic
//! is).

use laros_diagnostics::Code;

use crate::{Entry, at, check, diag};

/// The errors of `input`, and the text once the edit of each is made.
fn edited(entry: Entry, input: &str) -> (usize, String) {
    let checked = check(entry, input);
    let mut text = input.to_owned();
    // From the last on, so that each still stands where its error says.
    for diag in checked.diags.iter().rev() {
        if let Some(safe) = &diag.safe {
            let replaced = diag.over.as_ref().unwrap_or(&diag.at);
            text.replace_range(replaced.clone(), safe);
        }
    }
    (checked.diags.len(), text)
}

/// Asserts that the edits of each text of `rows` give the text beside it.
#[track_caller]
fn assert_edited(rows: &[(&str, &str)]) {
    for &(input, right) in rows {
        let (errors, text) = edited(Entry::Body, input);
        assert!(errors > 0, "no error in {input:?}");
        assert_eq!(text, right, "the edits of {input:?}");
    }
}

#[test]
fn an_edit_writes_a_space_where_it_would_become_one_word_or_operator_with_the_code_beside_it() {
    assert_edited(&[
        ("y = x<>=1\n", "y = x!= =1\n"),
        ("y = 1@if (a) 2 else 3\n", "y = 1 if (a) 2 else 3\n"),
        ("\"\"not f()\n", "\"\" ! f()\n"),
        // A `>` and an `=` that touch read as `>=`, also where the `>` closes type arguments.
        ("x>:=1\n", "x> =1\n"),
        ("f<string>:=1\n", "f<string> =1\n"),
        ("f<t>:=1\n", "f<t> =1\n"),
    ]);
    // "So the rest keeps its own error."
    for (text, sign) in [("y = x!= =1\n", "!="), ("x> =1\n", ">")] {
        let end = at(text, sign, 0).end;
        let rest = diag(
            Code::S065,
            end..end,
            "",
            &format!("a value is missing after `{sign}`"),
            &format!("Write the value, or remove the `{sign}`."),
        );
        assert_eq!(check(Entry::Body, text).diags, [rest], "{text:?}");
    }
}

#[test]
fn an_edit_beside_code_that_it_cant_join_keeps_the_writers_spacing() {
    assert_edited(&[
        ("y = x<>1\n", "y = x!=1\n"),
        ("y = x <> 1\n", "y = x != 1\n"),
        ("y = x <>1\n", "y = x !=1\n"),
        ("y = @if (a) 2 else 3\n", "y = if (a) 2 else 3\n"),
        ("y = (@if (a) 2 else 3)\n", "y = (if (a) 2 else 3)\n"),
        // The blank between the word and the call is the writer's.
        ("y = not f()\n", "y = ! f()\n"),
        ("y = [not f()]\n", "y = [! f()]\n"),
        ("x> :=1\n", "x> =1\n"),
        // A name stands between the `>` and the `=`.
        (
            "Map<string, List<T>> m:={}\n",
            "Map<string, List<T>> m={}\n",
        ),
    ]);
}

/// JavaScript's `...` has an error that writes all of `...not a` another way, and it's the one that's
/// shown. The `not` in it is recorded, with no edit: one of the `not` alone would leave a `!` behind the
/// `...`, where it's no operator.
#[test]
fn a_not_behind_a_spread_has_no_edit() {
    let not = |input: &str| {
        let start = input.find("not").expect("a `not`");
        diag(
            Code::S149,
            start..start + "not".len(),
            "not",
            "Laros has no `not`",
            "Write `!` instead.",
        )
    };
    for (input, spread, fix) in [
        (
            "x = [...not f(a), 3]\n",
            "...not f(a)",
            "To join lists, write (!f(a)).appendedAll(more). To add one item, write (!f(a)).appended(item).",
        ),
        (
            "g(...not a)\n",
            "...not a",
            "Write each argument, or let the function take a list and pass !a.",
        ),
    ] {
        let start = input.find("...").expect("a spread");
        let message = "`...` isn't valid Laros code";
        let whole = start..start + spread.len();
        let spread = diag(Code::S068, whole, spread, message, fix);
        let checked = check(Entry::Body, input);
        assert_eq!(checked.diags, std::slice::from_ref(&spread), "{input:?}");
        assert_eq!(checked.found, [spread, not(input)], "{input:?}");
    }
    // Beside a spread, or in parentheses in one, it's a value as anywhere else.
    assert_edited(&[
        ("x = [...l,\n  not a]\n", "x = [...l,\n  ! a]\n"),
        ("g(not a)\n", "g(! a)\n"),
    ]);
    let input = "x = [...(not a)]\n";
    let found = check(Entry::Body, input).found;
    assert_eq!(found.last(), Some(&not(input).safe("!")), "{found:?}");
}

/// The `2_` is a mistake itself, and an edit would copy it.
#[test]
fn an_error_whose_text_is_wrong_itself_has_no_edit() {
    assert_edited(&[
        ("y = 4 per 2_ hours\n", "y = 4 per 2_ hours\n"),
        ("y = 4 per 2 hours\n", "y = 4 per 2h\n"),
        ("y = 4 per 2_000 hours\n", "y = 4 per 2_000h\n"),
    ]);
}
