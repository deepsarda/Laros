//! `@length`, `@email` and the other checks in front of a field, a case's field or a newtype, by the type behind them
//! (API reference → 11.1 Forms → Field checks; 11.2 Uploads). Which arguments they take is checked in
//! `type_infer/arguments_of_attributes.rs`, and which declarations they stand in front of in `name_errors/attributes`.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F034, S020, S206, T015};

use crate::marked_rows::{Around, Row, assert_rows};
use crate::{RenderedDiag, file_diags_rendered, make_db};

/// What `@email` and `@uuid` go on: "On a `string` field or newtype".
const TEXT: &str = "`string`";
/// What `@length` goes on: "Characters of a string or a `Password`, or items of a list or a set".
const WITH_A_LENGTH: &str = "`string`, `Password`, `List` or `Set`";
/// What `@maxSize` and `@accept` go on: "On an `Upload` field", of one file or of several.
const FILES: &str = "`Upload` or `List<Upload>`";

const IN_A_FILE: Around<'static> = Around {
    path: "lib/a.lr",
    above: "\
import { Weight } from \"~/lib/units\"
record Item { string name }
newtype Total(number)
newtype Zip(string)
@email newtype WorkEmail(string)
",
    beside: &[("lib/units.lr", "newtype Weight(number)\n")],
};

/// The check called `name`, in front of a `found`.
fn checks_no(name: &str, found: &str, types: &str) -> Vec<Message> {
    vec![T015::CheckOfAnotherType { name, found, types }.into()]
}

fn right(row: &'static str) -> Row<'static> {
    (row, vec![])
}

#[test]
fn a_length_is_of_a_text_a_password_a_list_or_a_set() {
    let no_length = |found| checks_no("length", found, WITH_A_LENGTH);
    assert_rows(
        IN_A_FILE,
        vec![
            (
                "record A { «@length(max: 3) number n» }",
                no_length("number"),
            ),
            (
                "record A { «@length(max: 3) boolean b» }",
                no_length("boolean"),
            ),
            (
                "record A { «@length(max: 3) Map<string, number> m» }",
                no_length("Map<string, number>"),
            ),
            (
                "record A { «@length(max: 3) PlainDate day» }",
                no_length("PlainDate"),
            ),
            (
                "record A { «@length(max: 3) Upload file» }",
                no_length("Upload"),
            ),
            (
                "record A { «@length(max: 3) Item item» }",
                no_length("Item"),
            ),
            right("record A { @length(min: 1) string name }"),
            right("record A { @length(min: 10) Password password }"),
            right("record A { @length(min: 1) List<Item> items }"),
            right("record A { @length(min: 1) Set<number> sizes }"),
        ],
    );
}

#[test]
fn an_email_address_and_a_uuid_are_texts() {
    assert_rows(
        IN_A_FILE,
        vec![
            (
                "record A { «@email number contact» }",
                checks_no("email", "number", TEXT),
            ),
            (
                "record A { «@email List<string> contacts» }",
                checks_no("email", "List<string>", TEXT),
            ),
            (
                "record A { «@uuid number id» }",
                checks_no("uuid", "number", TEXT),
            ),
            right("record A { @email string contact }"),
            right("record A { @uuid string? id }"),
            // The newtype has the same check itself.
            right("record A { @email WorkEmail contact }"),
        ],
    );
}

#[test]
fn a_size_and_a_kind_of_file_are_of_uploads() {
    assert_rows(
        IN_A_FILE,
        vec![
            (
                "record A { «@maxSize(4MB) string photo» }",
                checks_no("maxSize", "string", FILES),
            ),
            (
                "record A { «@maxSize(4MB) List<string> photos» }",
                checks_no("maxSize", "List<string>", FILES),
            ),
            (
                "record A { «@accept(\"image/png\") number photo» }",
                checks_no("accept", "number", FILES),
            ),
            right("record A { @maxSize(4MB) Upload photo }"),
            right("record A { @maxSize(4MB) List<Upload> photos }"),
            right("record A { @maxSize(4MB) @accept(\"image/png\") Upload? photo }"),
        ],
    );
}

/// A field that may be `null`, a label and a newtype hold the value that's checked, as in the design's
/// `@email Pii<string> email`.
#[test]
fn a_check_looks_at_what_the_type_holds() {
    let no_length = || checks_no("length", "number", WITH_A_LENGTH);
    assert_rows(
        IN_A_FILE,
        vec![
            ("record A { «@length(max: 3) number? n» }", no_length()),
            ("record A { «@length(max: 3) Pii<number> n» }", no_length()),
            ("record A { «@length(max: 3) Total n» }", no_length()),
            // One of another file.
            ("record A { «@length(max: 3) Weight n» }", no_length()),
            right("record A { @length(min: 1) string? name }"),
            right("record A { @length(min: 1) Pii<string> name }"),
            right("record A { @length(min: 1) Zip zip }"),
            right("record A { @length(min: 1) Pii<Zip>? zip }"),
        ],
    );
}

#[test]
fn a_check_stands_in_front_of_a_cases_field_a_newtype_and_a_collections_field_too() {
    assert_rows(
        IN_A_FILE,
        vec![
            (
                "union Answer = Rated(@length(max: 3) number «stars») | Skipped",
                checks_no("length", "number", WITH_A_LENGTH),
            ),
            (
                "@length(max: 3) newtype «Count»(number)",
                checks_no("length", "number", WITH_A_LENGTH),
            ),
            right("union Answer = Written(@length(max: 3) string words) | Skipped"),
            right("@length(max: 3) newtype Code(string)"),
        ],
    );
    let content = Around {
        path: "recipes.content.lr",
        ..Around::default()
    };
    assert_rows(
        content,
        vec![
            (
                "collection Recipe from \"recipes/*.md\" { «@length(max: 3) number rank» }",
                checks_no("length", "number", WITH_A_LENGTH),
            ),
            right("collection Recipe from \"recipes/*.md\" { @length(min: 1) string title }"),
        ],
    );
}

/// The error stands at the field's name. A field that has none yet is marked as a whole, so the error has a line.
#[test]
fn a_check_in_front_of_a_cases_field_without_a_name_has_its_error_at_the_field() {
    let no_name = || Message::from(S020::NameAfterAType { kind: "field" });
    let no_email = || checks_no("email", "number", TEXT);
    assert_rows(
        IN_A_FILE,
        vec![
            ("union A = Contact(@email number «age»)", no_email()),
            (
                "union A = Contact(«@email number»«»)",
                [no_email(), vec![no_name()]].concat(),
            ),
            right("union A = Contact(@email string address)"),
            ("union A = Contact(@email string«»)", vec![no_name()]),
        ],
    );
}

#[test]
fn each_of_two_checks_has_its_own_error() {
    let path = "lib/a.lr";
    let text = "record A { @email @length(max: 3) number n }\n";
    let error = |name, types| {
        let field = "@email @length(max: 3) number n";
        let says = T015::CheckOfAnotherType {
            name,
            found: "number",
            types,
        };
        RenderedDiag::expected(says, path, text, field, 0)
    };
    assert_eq!(
        file_diags_rendered(&make_db(&[(path, text)]), path),
        [error("email", TEXT), error("length", WITH_A_LENGTH)]
    );
}

/// What a type parameter stands for isn't known here, and neither is a type that nothing declares.
#[test]
fn a_check_in_front_of_a_type_that_is_not_known_has_no_error() {
    assert_rows(
        IN_A_FILE,
        vec![
            right("record A<T> { @length(min: 1) T item }"),
            right("record A<T> { @length(min: 1) List<T> items }"),
            (
                "record A { @email «Contact» contact }",
                vec![F034::Unknown { name: "Contact" }.into()],
            ),
        ],
    );
}

/// `@maxSize` goes on no newtype at all, and that's the one error.
#[test]
fn a_check_that_can_not_stand_there_has_only_that_error() {
    let (name, places, here) = ("maxSize", "a field or a case's field", "a newtype");
    assert_rows(
        IN_A_FILE,
        vec![(
            "@«maxSize»(4MB) newtype Photo(string)",
            vec![S206::Misplaced { name, places, here }.into()],
        )],
    );
}

/// Nobody writes such a newtype, and Laros has to come to an end with it, with an error.
#[test]
fn a_check_in_front_of_a_newtype_that_is_made_of_itself_comes_to_an_end() {
    let path = "lib/a.lr";
    let text = "newtype Near(Far)\nnewtype Far(Near)\nrecord A { @email Near contact }\n";
    assert_ne!(file_diags_rendered(&make_db(&[(path, text)]), path), []);
}
