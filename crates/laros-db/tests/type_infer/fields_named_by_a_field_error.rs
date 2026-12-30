//! `FieldError { field: confirm, … }`: "`field:` takes the bare name of a field of the method's own record and
//! `itemField:` one of that list field's item record", and it's "built only inside a `@validate` method" (API
//! reference → 11.1 Forms → Field checks).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T015, T018};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::{InProject, assert_files};

const IN_A_CHECK: InProject<'static> = InProject {
    path: "lib/signup.lr",
    item: "check",
    before: "\
record Line { string item; number quantity }
record Signup {
  string email
  string confirm
  boolean agreed
  List<Line> lines
  List<Line>? gifts
  Pii<List<Line>> parcels
}

impl Signup {
  @validate
  function List<FieldError> check() {",
    after: "  }\n}\n",
    beside: &[],
    without_a_type: &[],
};

const TEXT: &str = "\"Look again\": string";

#[test]
fn it_names_a_field_of_the_record_and_one_of_an_item() {
    IN_A_CHECK.assert_types(&[
        (
            "return [FieldError { field: confirm, message: \"Look again\" }]",
            &[
                "confirm: FieldName<Signup>",
                TEXT,
                "FieldError { field: confirm, message: \"Look again\" }: FieldError",
                "[FieldError { field: confirm, message: \"Look again\" }]: List<FieldError>",
            ],
        ),
        // "`null` means the input as a whole."
        (
            "return [FieldError { field: null, message: \"Look again\" }]",
            &[
                "null: FieldName<Signup>?",
                TEXT,
                "FieldError { field: null, message: \"Look again\" }: FieldError",
                "[FieldError { field: null, message: \"Look again\" }]: List<FieldError>",
            ],
        ),
        (
            "return [FieldError { field: lines, item: 2, itemField: quantity, message: \"Look again\" }]",
            &[
                "lines: FieldName<Signup>",
                "2: number",
                "quantity: FieldName<Line>",
                TEXT,
                "FieldError { field: lines, item: 2, itemField: quantity, message: \"Look again\" }: FieldError",
                "[FieldError { field: lines, item: 2, itemField: quantity, message: \"Look again\" }]: List<FieldError>",
            ],
        ),
        // A list that may be left out.
        (
            "return [FieldError { field: gifts, item: 0, itemField: item, message: \"Look again\" }]",
            &[
                "gifts: FieldName<Signup>",
                "0: number",
                "item: FieldName<Line>",
                TEXT,
                "FieldError { field: gifts, item: 0, itemField: item, message: \"Look again\" }: FieldError",
                "[FieldError { field: gifts, item: 0, itemField: item, message: \"Look again\" }]: List<FieldError>",
            ],
        ),
    ]);
}

/// "A bare name there is always a field's, whatever else has that name in scope" (Language specification → Expressions
/// → Type names as values).
#[test]
fn it_names_the_field_beside_a_variable_of_that_name() {
    IN_A_CHECK.assert_types(&[
        (
            "number lines = 1\nreturn [FieldError { field: lines, item: lines, message: \"Look again\" }]",
            &[
                "1: number",
                "lines: FieldName<Signup>",
                "lines: number",
                TEXT,
                "FieldError { field: lines, item: lines, message: \"Look again\" }: FieldError",
                "[FieldError { field: lines, item: lines, message: \"Look again\" }]: List<FieldError>",
            ],
        ),
        (
            "return self.lines.map((Line quantity) => FieldError { field: lines, item: 0, itemField: quantity, message: quantity.item })",
            &[
                "self: Signup",
                "self.lines: List<Line>",
                "lines: FieldName<Signup>",
                "0: number",
                "quantity: FieldName<Line>",
                "quantity: Line",
                "quantity.item: string",
                "FieldError { field: lines, item: 0, itemField: quantity, message: quantity.item }: FieldError",
                "(Line quantity) => FieldError { field: lines, item: 0, itemField: quantity, message: quantity.item }: (Line) => FieldError",
                "self.lines.map((Line quantity) => FieldError { field: lines, item: 0, itemField: quantity, message: quantity.item }): List<FieldError>",
            ],
        ),
    ]);
}

#[test]
fn a_name_that_no_field_has_is_an_error() {
    let near = |record, field, near| -> Says {
        T015::NearField {
            record,
            field,
            near,
        }
        .into()
    };
    let unknown = |record, field, fields| -> Says {
        T015::UnknownField {
            record,
            field,
            fields,
        }
        .into()
    };
    let of_the_record = "return [FieldError { field: confirm, message: \"a\" }]";
    let of_an_item =
        "return [FieldError { field: lines, item: 2, itemField: quantity, message: \"a\" }]";
    IN_A_CHECK.assert_mended(vec![
        (
            "return [FieldError { field: «confrim», message: \"a\" }]",
            near("Signup", "confrim", "confirm"),
            of_the_record,
        ),
        (
            "return if (self.agreed) [] else [FieldError { field: «agred», message: \"a\" }]",
            near("Signup", "agred", "agreed"),
            "return if (self.agreed) [] else [FieldError { field: agreed, message: \"a\" }]",
        ),
        (
            "return [FieldError { field: lines, item: 2, itemField: «quantty», message: \"a\" }]",
            near("Line", "quantty", "quantity"),
            of_an_item,
        ),
    ]);
    IN_A_CHECK.assert_mistakes(vec![
        (
            "return [FieldError { field: «phone», message: \"a\" }]",
            unknown(
                "Signup",
                "phone",
                "`email`, `confirm`, `agreed`, `lines`, `gifts` and `parcels`",
            ),
            of_the_record,
        ),
        // A field of the record, and none of its items'.
        (
            "return [FieldError { field: lines, item: 2, itemField: «email», message: \"a\" }]",
            unknown("Line", "email", "`item` and `quantity`"),
            of_an_item,
        ),
    ]);
}

/// "`field:` takes a field's name, never an expression."
#[test]
fn a_text_or_the_fields_value_is_no_name() {
    let not_bare = |name| -> Says { T010::FieldNameNotBare { name }.into() };
    let right = "return [FieldError { field: confirm, message: \"a\" }]";
    IN_A_CHECK.assert_mended(vec![
        (
            "return [FieldError { field: «\"confirm\"», message: \"a\" }]",
            not_bare("confirm"),
            right,
        ),
        (
            "return [FieldError { field: «self.confirm», message: \"a\" }]",
            not_bare("confirm"),
            right,
        ),
        (
            "return [FieldError { field: «self.agreed», message: \"a\" }]",
            not_bare("agreed"),
            "return [FieldError { field: agreed, message: \"a\" }]",
        ),
        (
            "return [FieldError { field: lines, item: 2, itemField: «\"quantity\"», message: \"a\" }]",
            not_bare("quantity"),
            "return [FieldError { field: lines, item: 2, itemField: quantity, message: \"a\" }]",
        ),
    ]);
    IN_A_CHECK.assert_mistakes(vec![
        (
            "return [FieldError { field: «3», message: \"a\" }]",
            does_not_fit("number", "FieldName<Signup>?").into(),
            right,
        ),
        (
            "return [FieldError { field: «\"nope\"», message: \"a\" }]",
            does_not_fit("string", "FieldName<Signup>?").into(),
            right,
        ),
    ]);
}

/// `item:` goes "only on a field that's a `List`".
#[test]
fn only_a_list_has_an_item_to_point_at() {
    let no_list = |field| -> Says { T015::ItemOfNoList { field }.into() };
    let of_a_list = "return [FieldError { field: lines, item: 2, message: \"a\" }]";
    IN_A_CHECK.assert_mistakes(vec![
        (
            "return [FieldError { field: email, «item»: 2, message: \"a\" }]",
            no_list("email"),
            of_a_list,
        ),
        // One error for both.
        (
            "return [FieldError { field: email, «item»: 2, itemField: quantity, message: \"a\" }]",
            no_list("email"),
            "return [FieldError { field: lines, item: 2, itemField: quantity, message: \"a\" }]",
        ),
        (
            "return [FieldError { field: agreed, «itemField»: quantity, message: \"a\" }]",
            no_list("agreed"),
            "return [FieldError { field: agreed, message: \"a\" }]",
        ),
        // A slip in the name of a list says nothing about its items.
        (
            "return [FieldError { field: «linse», item: 2, message: \"a\" }]",
            T015::NearField {
                record: "Signup",
                field: "linse",
                near: "lines",
            }
            .into(),
            of_a_list,
        ),
    ]);
    IN_A_CHECK.assert_types(&[
        (
            "return [FieldError { field: parcels, item: 0, itemField: item, message: \"Look again\" }]",
            &[
                "parcels: FieldName<Signup>",
                "0: number",
                "item: FieldName<Line>",
                TEXT,
                "FieldError { field: parcels, item: 0, itemField: item, message: \"Look again\" }: FieldError",
                "[FieldError { field: parcels, item: 0, itemField: item, message: \"Look again\" }]: List<FieldError>",
            ],
        ),
        // "`null`: the field as a whole", and "the item as a whole".
        (
            "return [FieldError { field: email, item: null, itemField: null, message: \"Look again\" }]",
            &[
                "email: FieldName<Signup>",
                "null: number?",
                "null: FieldName<Unknown>?",
                TEXT,
                "FieldError { field: email, item: null, itemField: null, message: \"Look again\" }: FieldError",
                "[FieldError { field: email, item: null, itemField: null, message: \"Look again\" }]: List<FieldError>",
            ],
        ),
    ]);
}

/// `itemField:` goes "only with `item:`".
#[test]
fn a_field_of_an_item_needs_the_item() {
    let no_item = || -> Says { T015::ItemFieldWithoutItem {}.into() };
    let right =
        "return [FieldError { field: lines, item: 0, itemField: quantity, message: \"a\" }]";
    IN_A_CHECK.assert_mistakes(vec![
        (
            "return [FieldError { field: lines, «itemField»: quantity, message: \"a\" }]",
            no_item(),
            right,
        ),
        (
            "return [FieldError { field: lines, item: null, «itemField»: quantity, message: \"a\" }]",
            no_item(),
            right,
        ),
    ]);
}

#[test]
fn only_a_validate_method_makes_one() {
    let outside =
        |field| -> Vec<Message> { vec![T018::FieldErrorOutsideValidate { field }.into()] };
    let signup = |rest: &str| format!("record Signup {{ string email; string confirm }}\n{rest}\n");
    let rows = [
        (
            "function List<FieldError> check(Signup s) { return [«FieldError { field: confirm, message: s.email }»] }",
            outside("confirm"),
        ),
        // The input as a whole has no name to put into the advice.
        (
            "function FieldError tooLong() { return «FieldError { field: null, message: \"a\" }» }",
            outside("email"),
        ),
        // A slip in the name is no second mistake.
        (
            "function FieldError differ() { return «FieldError { field: confrim, message: \"a\" }» }",
            outside("confrim"),
        ),
        // One that a validator calls.
        (
            "\
impl Signup {
  @validate
  function List<FieldError> check() { return [self.differ()] }
  function FieldError differ() { return «FieldError { field: confirm, message: \"a\" }» }
}",
            outside("confirm"),
        ),
        (
            "\
impl Signup {
  @validate
  function List<FieldError> check() {
    if (self.email == self.confirm) { return [] }
    return [FieldError { field: confirm, message: self.differ() }]
  }
  function string differ() { return \"@{self.email} isn't @{self.confirm}\" }
}",
            vec![],
        ),
        // Reading one, and what the advice for a save says.
        (
            "function string? first(List<FieldError> errors) { return errors.first?.field?.text }",
            vec![],
        ),
        (
            "union SignupError = @field(email, \"It has an account.\") EmailTaken | Closed",
            vec![],
        ),
    ];
    let rows: Vec<_> = rows
        .into_iter()
        .map(|(rest, says)| (signup(rest), says))
        .collect();
    let files = rows.iter();
    let files = files.map(|(marked, says)| ("lib/signup.lr", marked.as_str(), says.clone()));
    assert_files(&[], files.collect());
}
