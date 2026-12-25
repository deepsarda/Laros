//! A typed binding is a type and a name, and a function type is a type: `Binding = [ Type ]
//! value_identifier` (Language specification → Patterns → Grammar). "A typed binding names a type
//! case" (Pattern forms, rule 4), and a function type can be a union's member. So a `(` that starts
//! a pattern is only an error where no such type follows.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, at, diag};

#[test]
fn a_function_type_and_a_name_are_a_pattern() {
    let input = concat!(
        "x = match (h) {\n",
        "  (() => void) g => g()\n",
        "  () => void g => g()\n",
        "  (number) => string g => g(1)\n",
        "  (number, string) => List<string>? g => g(1, \"a\")\n",
        "  (() => void)? g => 1\n",
        "  Wrapped((() => void) g) | () => void g => g()\n",
        "  string s => s\n",
        "}\n",
        "y = 2\n",
    );
    let checked = assert_parse("function_types_in_patterns", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::TYPED_PAT), 8);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 7);
}

/// No pattern stands in parentheses of its own, so one that does is one error, and its arm and the
/// arms around it stay.
#[test]
fn a_pattern_in_parentheses_is_one_error_and_every_arm_stays() {
    for (name, pattern) in [
        ("a_number_in_parentheses_as_a_pattern", "(1)"),
        ("a_name_in_parentheses_as_a_pattern", "(c)"),
        ("cases_in_parentheses_as_a_pattern", "(A | B)"),
        ("empty_parentheses_as_a_pattern", "()"),
        ("a_typed_binding_in_parentheses_as_a_pattern", "(User u)"),
    ] {
        let input = format!("x = match (h) {{\n  0 => 1\n  {pattern} => 2\n  _ => 3\n}}\ny = 2\n");
        let expected = [diag(
            S020 {
                expected: NoteId::APattern,
                found: NoteId::Quoted.with(["("]),
                fix: NoteId::AddHere.with([NoteId::APattern]),
            },
            at(&input, "(", 1),
            "(",
        )];
        let checked = assert_parse(name, Entry::Body, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 3, "{input}");
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2, "{input}");
    }
}
