//! A declaration in a body written as another language writes it: one error at its first word, or
//! over its type, "which says what to write here", and "the name in such a declaration counts as
//! declared" (Language specification → Declarations → The order of parts).

use laros_diagnostics::{messages::S102, words::Place};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_errors, assert_parse, at, diag, of_word};

/// "A variable, a field or a parameter can't have" the type `void`, "because there would be nothing to
/// put in it" (Language specification → Types → void and never).
#[test]
fn a_mounted_value_of_the_type_void_is_one_error_over_the_void() {
    let input = "mount void x = f()\ny = 2\n";
    let checked = assert_parse(
        "mounted_void",
        Entry::Body,
        input,
        &[diag(S102 { name: "x" }, at(input, "void", 0), "void")],
    );
    assert_eq!(checked.count(SyntaxKind::MOUNT_DECL), 1);
}

/// What's wrong is the type, so the value it lacks is no second error.
#[test]
fn a_name_of_the_type_void_with_no_value_is_one_error_over_the_void() {
    let input = "void x\ny = 2\n";
    let checked = assert_parse(
        "void_and_a_name",
        Entry::Body,
        input,
        &[diag(S102 { name: "x" }, at(input, "void", 0), "void")],
    );
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1);
}

#[test]
fn a_class_of_another_language_in_a_body_is_one_error_with_its_block() {
    let input = "class X implements Y { a() }\ny = 2\n";
    let expected = [of_word("class", Place::Declaration, at(input, "class", 0))];
    let checked = assert_errors(Entry::Body, input, &expected);
    assert_eq!(checked.root().children().count(), 2);
}
