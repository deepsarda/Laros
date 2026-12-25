//! What `laros fix` writes on its own is read by nobody first, so each of its edits has to be right:
//! it mends the error it's of, and leaves the code beside it as it was. Checked on texts mixed from
//! the compiler's own tests' (`mixed_texts`), each read once more with each edit made alone.
//!
//! A mistake may hide another, so an error that wasn't there before is no fault of the edit: in
//! `string a: string`, the second `string` goes, and then `a` has no value. The parser's own tests
//! are held to more (`parser_tests/edits.rs`): there, each error that another hides is listed.

mod edit;

use laros_base::{TextRange, TextSize};
use laros_diagnostics::Diagnostic;
use laros_syntax::{Parse, SyntaxKind, SyntaxToken};
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input};

use crate::invariants::errors_of;
use crate::mixed_texts::mixed;
use edit::{Edit, range_of};

/// Cases per run, sized for a few seconds in an optimized build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 5_000;

/// How many edits of one text are tried: each reads the whole text again.
const MOST_EDITS: usize = 6;

/// An edit that does something other than mend its own error.
#[derive(Debug, PartialEq, Eq)]
struct Fault {
    /// The error's code, and what its edit writes in place of what.
    edit: String,
    what: &'static str,
    detail: String,
}

/// What's wrong with the edit of `before[mended]`, if it has one. `before` holds all the errors of
/// `text`, whose parse is `parsed`.
fn fault(
    entry: &str,
    text: &str,
    parsed: &Parse,
    before: &[Diagnostic],
    mended: usize,
) -> Option<Fault> {
    let error = &before[mended];
    let edit = Edit::of(error)?;
    let fault = |what, detail| {
        let edit = format!("{:?}: {}", error.code(), edit.in_words(text));
        Some(Fault { edit, what, detail })
    };
    if !edit.is_in_order() {
        return fault("its changes overlap", format!("{edit:?}"));
    }
    let edited = edit.made_in(text);
    let (parsed_again, mut after) = errors_of(entry, &edited);

    let is_joined = |&(before, after): &(usize, usize)| {
        code_over(parsed, before).is_none() && code_over(&parsed_again, after).is_some()
    };
    if let Some((_, side)) = edit.sides().into_iter().find(is_joined) {
        let joined = code_over(&parsed_again, side);
        let detail = format!("{edited:?} has {joined:?} on both sides of byte {side}");
        return fault("what it writes joins the code beside it", detail);
    }

    // One of the others may be of the same code, and stand where the mended one stood by now.
    for (_, other) in before.iter().enumerate().filter(|&(i, _)| i != mended) {
        let stays = |now: &Diagnostic| {
            now.code() == other.code() && edit.moves(&range_of(other), &range_of(now))
        };
        if let Some(stays) = after.iter().position(stays) {
            after.remove(stays);
        }
    }
    let is_again = |now: &&Diagnostic| {
        now.code() == error.code() && edit.is_where(&range_of(error), range_of(now).start)
    };
    let again = after.iter().find(is_again)?;
    let detail = format!("{edited:?} has it at {:?}", range_of(again));
    fault("the same error is there again", detail)
}

/// The word or the sign of code that stands on both sides of byte `at`. Text goes on beside what's
/// written in it, and so do spaces and comments.
fn code_over(parsed: &Parse, at: usize) -> Option<SyntaxToken> {
    let root = parsed.syntax();
    let at = TextSize::try_from(at).expect("a short text");
    let one = TextSize::new(1);
    if at < one || at >= root.text_range().end() {
        return None;
    }
    let both_sides = TextRange::new(at - one, at + one);
    let token = root.covering_element(both_sides).into_token()?;
    let kind = token.kind();
    let is_text = kind.is_trivia()
        || matches!(
            kind,
            SyntaxKind::STRING_TEXT
                | SyntaxKind::BAD_STRING
                | SyntaxKind::MARKUP_TEXT
                | SyntaxKind::ATTR_TEXT
                | SyntaxKind::CSS_TEXT
                | SyntaxKind::CSS_STRING
                | SyntaxKind::CSS_URL
                | SyntaxKind::CSS_BAD_URL
                | SyntaxKind::CSS_UNCLOSED_URL
                | SyntaxKind::DESIGN_TOKEN_VALUE
        );
    (!is_text).then_some(token)
}

/// The first fault of `text`'s edits, and how many were tried.
fn first_fault(entry: &str, text: &str) -> (usize, Option<Fault>) {
    let (parsed, errors) = errors_of(entry, text);
    let edited = (0..errors.len()).filter(|&at| errors[at].edit.is_some());
    let tried: Vec<usize> = edited.take(MOST_EDITS).collect();
    let fault = tried
        .iter()
        .find_map(|&at| fault(entry, text, &parsed, &errors, at));
    (tried.len(), fault)
}

fn check(input: &Input) -> Result<Exercised, Failure> {
    let mut exercised = Vec::new();
    for (entry, text) in &input.files {
        let (tried, fault) = first_fault(entry, text);
        if let Some(Fault { edit, what, detail }) = fault {
            let signature = format!("{edit}: {what}");
            return Err(Failure::new(
                "an edit mends its own error",
                signature,
                detail,
            ));
        }
        exercised.extend(["an edit"].repeat(tried));
    }
    Ok(exercised)
}

#[test]
fn each_edit_mends_its_own_error_and_leaves_the_code_beside_it() {
    let summary = Fuzz::new("suggested edits", CASES).run(mixed, check);
    summary.assert_share("an edit", 2);
}

/// The edits that once joined the code beside them, or left their error, each with what it makes now. A
/// `not` behind a `...` has none, since a `!` there would be no operator.
#[test]
fn an_edit_keeps_apart_from_the_code_beside_it() {
    for (text, edited) in [
        ("a ==== b\n", Some("a == b\n")),
        ("a !=== b\n", Some("a != b\n")),
        ("x>:=1\n", Some("x> =1\n")),
        ("x<>=1\n", Some("x!= =1\n")),
        ("d?:=1\n", Some("d?? =1\n")),
        ("x = 1@if\n", Some("x = 1 if\n")),
        ("s@match", Some("s match")),
        ("\"\"not f()\n", Some("\"\" ! f()\n")),
        ("\"\"`,`", Some("\"\" \",\"")),
        ("x = [...not f(a)]\n", None),
    ] {
        let count = usize::from(edited.is_some());
        assert_eq!(first_fault("body", text), (count, None), "{text:?}");
        let (_, errors) = errors_of("body", text);
        let edits: Vec<String> = errors
            .iter()
            .filter_map(|error| Some(Edit::of(error)?.made_in(text)))
            .collect();
        assert_eq!(edits, Vec::from_iter(edited), "{text:?}");
    }
}
