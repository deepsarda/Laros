//! A feature that ships later is one error saying so (Overview → About this document, the *later* mark;
//! Guide → More features → Translations; Language specification → Types → Markup types).

use laros_diagnostics::Code;

use crate::{Entry, assert_parse, at, diag};

#[test]
fn a_messages_block_is_one_error_and_one_error_node() {
    let input = "messages {\n  greeting(string name) = \"Hi {name}!\"\n}\n";
    let checked = assert_parse(
        "messages_block_ships_later",
        Entry::File,
        input,
        &[diag(
            Code::S035,
            at(input, "messages", 0),
            "messages",
            "`messages` ships later, so it isn't available in this version",
            "In v1 an app has one language: write its text in markup.",
        )],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::ERROR), 1);
}
