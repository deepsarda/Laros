//! The words that start a statement in other languages, like `switch` and `loop`, as the names of fields.
//! "These words aren't keywords" (Language specification → Statements → Statements of other languages), so
//! each may name one.

use laros_syntax::SyntaxKind;

use super::names_that_stand_for_their_fields::no_colon;
use crate::{Entry, assert_parse, at, check};

/// "These words aren't keywords", and a `:` after one says that it's a name here.
#[test]
fn such_a_word_with_a_colon_after_it_is_a_name() {
    let input = concat!(
        "g({ try: 1, loop: 2, do: 3, throw: 4, switch: 5, unless: 6, until: 7, foreach: 8 })\n",
        "x = Todo { try: 1, loop: 2 }\n",
        "x = { throw: throw }\n",
    );
    let checked = assert_parse(
        "names_that_are_words_of_other_languages",
        Entry::Body,
        input,
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 0);
}

/// Alone, one is a name that stands for its field, as any other is.
#[test]
fn such_a_word_alone_in_braces_stands_for_its_field() {
    let input = "g({ loop, do })\ny = 2\n";
    let start = at(input, "loop", 0).start;
    let expected = no_colon(start, "loop", ",", "{ loop: loop, do: do }");
    assert_eq!(check(Entry::Body, input).diags, [expected]);
}
