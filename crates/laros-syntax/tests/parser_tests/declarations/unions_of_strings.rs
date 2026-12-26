//! `union Status = "open" | "closed"`, TypeScript's union of strings after Laros's word. A case is a
//! name (Language specification → Types → Unions), so each union has one error, at the first string,
//! and its other members stay in the tree.

use laros_diagnostics::messages::S204;
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_errors, at, diag};

#[test]
fn a_union_of_strings_keeps_its_other_members_and_the_declarations_around_it() {
    let input = concat!(
        "union Status = \"open\" | \"closed\"\n",
        "union Level =\n",
        "  | \"low\"\n",
        "  | \"high\"\n",
        "record R { string s }\n",
        "union Mixed = Open | \"held\" | Closed(string by) | \"gone\"\n",
        "union Fine = Open | Closed(string by)\n",
    );
    let error = |found: &str| diag(S204::Values {}, at(input, found, 0), found);
    let checked = assert_errors(
        Entry::File,
        input,
        &[error("\"open\""), error("\"low\""), error("\"held\"")],
    );
    assert_eq!(checked.count(SyntaxKind::UNION_DECL), 4);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}
