//! What must hold for the edit of an error in any text: `laros fix` can make it, and can read what it gives.
//! Checked on texts mixed from the compiler's own tests' (`mixed_texts`), with each edit made alone.
//!
//! Whether an edit is the right one isn't asked here, since no edit is for every text there is. The agreed
//! examples (`programs/mistakes`) and the parser's own tests (`parser_tests/edits.rs`) check that.

use std::ops::Range;

use laros_diagnostics::{Change, Diagnostic};
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input};

use crate::invariants::errors_of;
use crate::mixed_texts::mixed;

/// Cases per run, sized for a few seconds in an optimized build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 5_000;

/// How many edits of one text are tried: each reads the whole text again.
const MOST_EDITS: usize = 6;

/// `text` once the edit of `error` is made, if it has one. Panics at a change that starts before the last
/// one ends, or that isn't on characters of the text.
fn edited(text: &str, error: &Diagnostic) -> Option<String> {
    let (mut edited, mut end) = (String::new(), 0);
    for change in &error.edit.as_ref()?.changes {
        let Change::Text { at, text: new, .. } = change else {
            panic!("a syntax error renames a file: {error:?}");
        };
        let at = at.direct_range();
        let at: Range<usize> = at.expect("a syntax error's edit is in its text").into();
        edited.extend([&text[end..at.start], new]);
        end = at.end;
    }
    Some(edited + &text[end..])
}

fn check(input: &Input) -> Result<Exercised, Failure> {
    let mut exercised = Vec::new();
    for (entry, text) in &input.files {
        let (_, errors) = errors_of(entry, text);
        let edits = errors.iter().filter_map(|error| edited(text, error));
        for edited in edits.take(MOST_EDITS) {
            let (parsed, _) = errors_of(entry, &edited);
            if parsed.syntax().text() != edited.as_str() {
                return Err(Failure::new(
                    "lossless",
                    "the tree's text isn't the text with the edit made",
                    format!("{edited:?}"),
                ));
            }
            exercised.push("an edit");
        }
    }
    Ok(exercised)
}

#[test]
fn a_text_with_an_edit_made_parses_losslessly() {
    let summary = Fuzz::new("suggested edits", CASES).run(mixed, check);
    summary.assert_share("an edit", 2);
}

#[test]
fn a_comparison_with_one_equals_sign_too_many_is_mended_as_a_whole() {
    for (text, right) in [("a ==== b\n", "a == b\n"), ("a !=== b\n", "a != b\n")] {
        let (_, errors) = errors_of("body", text);
        let edits: Vec<String> = errors.iter().filter_map(|e| edited(text, e)).collect();
        assert_eq!(edits, [right], "{text:?}");
        assert_eq!(errors_of("body", right).1, [], "{right:?}");
    }
}

/// `if (open) return (<p>Hi</p>);`, as in React. The braces that the branch gets stand where the parentheses and the `;`
/// go away.
#[test]
fn a_return_in_parentheses_with_a_semicolon_becomes_a_branch_in_braces() {
    let card = |line: &str| format!("component Card(boolean open) {{\n  {line}\n}}\n");
    for (line, right) in [
        ("if (open) return (<p>Hi</p>);", "if (open) { <p>Hi</p> }"),
        (
            "if (open) { <p>Hi</p> } else return (<p>Bye</p>);",
            "if (open) { <p>Hi</p> } else { <p>Bye</p> }",
        ),
    ] {
        let (text, right) = (card(line), card(right));
        let (_, errors) = errors_of("file", &text);
        let edits: Vec<String> = errors.iter().filter_map(|e| edited(&text, e)).collect();
        assert_eq!(edits, [right.as_str()], "{text:?}");
        assert_eq!(errors_of("file", &right).1, [], "{right:?}");
    }
    // The random programs found it in this one, where only making the edits matters.
    let text = "component)if()return();";
    for error in errors_of("file", text).1 {
        edited(text, &error);
    }
}
