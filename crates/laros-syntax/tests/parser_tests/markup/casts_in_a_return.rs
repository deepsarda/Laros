//! `return <boolean>(b)`, TypeScript's cast after a `return`. `boolean` alone in the brackets is a
//! type's word, so there's no tag (Language specification → Markup → Modes → Where a tag can start,
//! rule 1), and it's one mistake, as after a `=`.

use laros_diagnostics::{NoteId, messages::S065};
use laros_syntax::SyntaxKind;

use crate::recovery::behind_the_token_before;
use crate::{Entry, assert_parse, diag};

#[test]
fn a_returned_cast_to_a_types_word_is_one_error_where_the_value_goes() {
    let input = "return <boolean>(b)\n";
    let checked = assert_parse(
        "a_cast_as_a_returned_value",
        Entry::Body,
        input,
        &[diag(
            S065 {
                sign: "return",
                what: NoteId::MissingValue,
            },
            behind_the_token_before(input, "<", 0),
            "",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 0);
}
