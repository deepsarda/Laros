//! A part that a declaration, a `match` or a member always has, left out where nothing else on its
//! line is wrong. Its error says what was expected, and stands right behind the token before it
//! (docs/errors.md → What an error looks like). Each is one error, and whatever is written stays.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_errors, at, diag};

/// `CasePattern`, `Binding` and the other patterns all have a token, and an arm starts with one
/// (Patterns → Grammar).
#[test]
fn an_arm_with_no_pattern_is_one_error_at_its_arrow_and_keeps_its_value() {
    for (entry, input) in [
        (Entry::Body, "match (a) { => 1 }\nb()\n"),
        (Entry::Body, "x = match (a) {\n  => 1\n  _ => 2\n}\nb()\n"),
        (Entry::Content, "<p>@match (a) { => \"b\" }</p>\n"),
    ] {
        let expected = [diag(
            S020::Leftover {
                found: NoteId::Quoted.with(["=>"]),
            },
            at(input, "=>", 0),
            "=>",
        )];
        let checked = assert_errors(entry, input, &expected);
        let arms = input.matches("=>").count();
        assert_eq!(checked.count(SyntaxKind::MATCH_ARM), arms, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::ERROR), 0, "{input:?}");
    }
}
