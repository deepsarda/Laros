//! "`newtype Email = string`: a newtype's base type goes in parentheses, `newtype Email(string)`"
//! (Language specification → Declarations → Scope, the table of types and names written as in
//! another language, whose error "covers all of what's written"). It's a declaration all the same,
//! and what's before and below it reads as it does around the right one.

use laros_diagnostics::{NoteId, messages::S178};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error over `written`, which starts at `start`.
fn in_parentheses(start: usize, written: &str, right: &str) -> Diag {
    diag(
        S178 {
            what: NoteId::ABaseGoesInParentheses,
            fix: NoteId::WriteType.with([right]),
        },
        start..start + written.len(),
        written,
    )
}

/// Where a newtype is declared. A comment on its line belongs to no one.
const PLACES: [&str; 7] = [
    "§\n",
    "§\nrecord R { string s }\n",
    "§\nnewtype Id(string)\nfunction void f() { }\n",
    "export §\nnumber a = 1\n",
    "@email §\nrecord R { string s }\n",
    "number a = 1\n§ <!-- a note -->\n\n@email\nexport newtype Mail(string)\n",
    "record R { string s }\n§",
];

#[test]
fn a_base_type_with_no_parentheses_is_one_error_over_the_newtype() {
    let mut wrong = Vec::new();
    let written = [
        ("newtype Email = string", "newtype Email(string)"),
        ("newtype Email=string", "newtype Email(string)"),
        (
            "newtype Email = List<string>",
            "newtype Email(List<string>)",
        ),
        ("newtype Email = string?", "newtype Email(string?)"),
        ("newtype Email = int", "newtype Email(number)"),
        ("newtype Email = string[]", "newtype Email(List<string>)"),
        ("newtype Email: string", "newtype Email(string)"),
        ("newtype Email string", "newtype Email(string)"),
    ];
    for place in PLACES {
        for (newtype, right) in written {
            wrong.extend(differs((Entry::File, place), newtype, right, |start| {
                in_parentheses(start, newtype, right).safe(right)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * written.len());
}

/// What isn't one type can't stand in the parentheses either, so the advice is the declaration it
/// is in Laros, which `laros fix` leaves to its writer.
#[test]
fn a_newtype_of_what_is_no_one_type_shows_the_declaration_it_is() {
    let one_type = "a newtype holds one type";
    let written = [
        (
            "newtype Id = string | number",
            one_type,
            "Write `union Id = string | number`.",
        ),
        (
            "newtype Id = { name: string }",
            one_type,
            "Write `record Id { string name }`.",
        ),
        (
            "newtype Id = any",
            "a newtype's base type goes in parentheses",
            "Write the type it holds, as in `newtype Id(string)`.",
        ),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for (newtype, message, fix) in written {
            // It stays the newtype it's written as, around which nothing changes.
            let right = "newtype Id(string)";
            wrong.extend(differs((Entry::File, place), newtype, right, |start| {
                Diag {
                    message: message.to_owned(),
                    fix: fix.to_owned(),
                    ..in_parentheses(start, newtype, right)
                }
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * written.len());
}

/// With no base type there's none to put in the parentheses, so the advice shows one, and
/// `laros fix` leaves it.
#[test]
fn a_newtype_with_nothing_after_its_equals_sign_shows_a_base_type() {
    for below in ["", "\n", "\nrecord R { string s }\n", "\nnumber a = 1\n"] {
        let input = format!("newtype Email ={below}");
        let checked = check(Entry::File, &input);
        assert_eq!(
            checked.diags,
            [in_parentheses(
                0,
                "newtype Email =",
                "newtype Email(string)"
            )],
            "{input:?}"
        );
        assert_eq!(checked.count(SyntaxKind::NEWTYPE_DECL), 1, "{input:?}");
        let kept = checked.count(SyntaxKind::RECORD_DECL) + checked.count(SyntaxKind::VALUE_DECL);
        assert_eq!(kept, usize::from(below.len() > 1), "{input:?}");
    }
}

/// The whole tree of three, the attribute and the `export` before them included.
#[test]
fn a_newtype_with_an_equals_sign_keeps_its_name_and_its_attributes() {
    let input = concat!(
        "@email export newtype Email = string\n",
        "newtype Tags = string[]\n",
        "newtype Id(string)\n",
        "record R { Email email; Tags tags; Id id }\n",
    );
    let over = |written: &str, right: &str| {
        in_parentheses(at(input, written, 0).start, written, right).safe(right)
    };
    assert_parse(
        "newtypes_with_an_equals_sign",
        Entry::File,
        input,
        &[
            over("newtype Email = string", "newtype Email(string)"),
            over("newtype Tags = string[]", "newtype Tags(List<string>)"),
        ],
    );
}
