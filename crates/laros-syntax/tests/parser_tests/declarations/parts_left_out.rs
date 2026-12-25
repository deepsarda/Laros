//! A part that a declaration, a `match` or a member always has, left out where nothing else on its
//! line is wrong. Its error says what was expected, and stands right behind the token before it
//! (docs/errors.md → What an error looks like). Each is one error, and whatever is written stays.

use laros_diagnostics::{Arg, NoteId};
use laros_syntax::SyntaxKind;

use super::{missing, missing_at_the_end, missing_before};
use crate::{Diag, Entry, assert_parse, check};

/// `CasePattern`, `Binding` and the other patterns all have a token, and an arm starts with one
/// (Patterns → Grammar).
#[test]
fn an_arm_with_no_pattern_is_one_error_at_its_arrow_and_keeps_its_value() {
    for (name, entry, input) in [
        (
            "arm_with_no_pattern",
            Entry::Body,
            "match (a) { => 1 }\nb()\n",
        ),
        (
            "arm_with_no_pattern_above_another",
            Entry::Body,
            "x = match (a) {\n  => 1\n  _ => 2\n}\nb()\n",
        ),
        (
            "arm_with_no_pattern_in_markup",
            Entry::Content,
            "<p>@match (a) { => \"b\" }</p>\n",
        ),
    ] {
        let expected = [missing(input, Arg::from(NoteId::APattern), "=>", 0)];
        let checked = assert_parse(name, entry, input, &expected);
        let arms = input.matches("=>").count();
        assert_eq!(checked.count(SyntaxKind::MATCH_ARM), arms, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::ERROR), 0, "{input:?}");
    }
}

/// `Clause = Constraint | "requires" TypeList | "uses" TypeList | "reports" Type`, and a `TypeList`
/// has at least one type (Effects and contexts → Clauses). A `where` has at least one bound, which
/// starts with a type parameter's name (Generics).
const CLAUSES: [(&str, &str); 4] = [
    ("where", "a name"),
    ("requires", "a type"),
    ("uses", "a type"),
    ("reports", "a type"),
];

/// The function with `clause` after its parameters and `rest` after the clause.
fn function_with(clause: &str, rest: &str) -> String {
    format!("expose function void f(){clause}{rest}")
}

#[test]
fn a_clause_with_nothing_after_its_word_is_one_error_and_the_function_keeps_its_body() {
    let below = "record R { string s }\n";
    for (word, item) in CLAUSES {
        let input = function_with(&format!(" {word}"), &format!(" {{ g() }}\n{below}"));
        let name = format!("empty_{word}_clause");
        let expected = [missing_before(&input, item, "{", 0)];
        let checked = assert_parse(&name, Entry::File, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::CLAUSE), 1, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::BLOCK), 1, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1, "{input:?}");
    }
}

/// A comma list with no brackets "takes no last comma" (Grammar notation).
#[test]
fn a_clause_that_ends_with_a_comma_is_one_error_and_the_function_keeps_its_body() {
    for (list, item) in [
        ("where T is Eq,", "a name"),
        ("requires Viewer,", "a type"),
        ("uses Db,", "a type"),
    ] {
        let input = function_with(&format!(" {list}"), " { g() }\n");
        let checked = check(Entry::File, &input);
        assert_eq!(
            checked.diags,
            [missing_before(&input, item, "{", 0)],
            "{input:?}"
        );
        assert_eq!(checked.count(SyntaxKind::CLAUSE), 1, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::BLOCK), 1, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::ERROR), 0, "{input:?}");
    }
}

/// Text that breaks off at the end of the file, and what goes there.
#[test]
fn what_breaks_off_at_the_end_of_a_file_is_one_error_there() {
    for (name, entry, input, item) in [
        (
            "member_missing_at_the_end",
            Entry::Body,
            "x = a.",
            "a member name",
        ),
        (
            "nullable_member_missing_at_the_end",
            Entry::Body,
            "x = a?.",
            "a member name",
        ),
        (
            "union_member_missing_after_a_bar_at_the_end",
            Entry::File,
            "union A = B |",
            "a union member",
        ),
        (
            "union_member_missing_after_the_equals_sign_at_the_end",
            Entry::File,
            "union A =",
            "a union member",
        ),
    ] {
        let expected: [Diag; 1] = [missing_at_the_end(input, item)];
        assert_parse(name, entry, input, &expected);
    }
}
