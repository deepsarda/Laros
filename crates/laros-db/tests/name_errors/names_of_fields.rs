//! A field's bare name, in `FieldError`'s `field:` and `itemField:` and in the first argument
//! of `@field`, "is always a field's, whatever else has that name in scope" (Language
//! specification → Expressions → Type names as values). Its record is found by type checking, so
//! name lookup has nothing to say about it, and everything to say about the names beside it.

use crate::{assert_errors, assert_no_errors, unknown, unknown_function, unknown_or_text};

/// The names are fields alone in the first file. In the second they're a function's and a
/// record's that an import brings in, a constant's and a parameter's too.
#[test]
fn a_fields_bare_name_is_no_error_whatever_else_has_its_name() {
    assert_no_errors(&[
        (
            "lib/signup.lr",
            concat!(
                "record Line { string item; number quantity }\n",
                "record SignupInput { string email; string confirm; List<Line> lines }\n",
                "impl SignupInput {\n",
                "  @validate\n",
                "  function List<FieldError> check() {\n",
                "    if (self.email != self.confirm) {\n",
                "      return [FieldError { field: confirm, message: \"They differ.\" }]\n",
                "    }\n",
                "    return [\n",
                "      FieldError { field: lines, item: 2, itemField: quantity, message: \"Too many\" },\n",
                "      FieldError { field: null, itemField: null, message: \"Not now\" },\n",
                "    ]\n",
                "  }\n",
                "}\n",
                "union SignupError = @field(email, \"It has an account.\") EmailTaken | Closed\n",
            ),
        ),
        (
            "lib/names.lr",
            concat!(
                "function string confirm() { return \"a\" }\n",
                "number quantity = 1\n",
            ),
        ),
        (
            "lib/order.lr",
            concat!(
                "import { confirm } from \"./names\"\n",
                "string email = confirm()\n",
                "function List<FieldError> check(number quantity) {\n",
                "  return [\n",
                "    FieldError { field: confirm, item: quantity, message: email },\n",
                "    FieldError { field: email, itemField: quantity, message: confirm() },\n",
                "  ]\n",
                "}\n",
                "union OrderError = @field(confirm, \"a\") A | @field(email, email) B\n",
            ),
        ),
    ]);
}

#[test]
fn an_unknown_name_beside_a_fields_is_still_an_error() {
    let nope = || unknown_or_text("nope");
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "record Sort { string field; string itemField }\n",
                "function string by(string field) { return field }\n",
                "function FieldError f() {\n",
                "  Sort s = Sort { field: «nope», itemField: «nope» }\n",
                "  Sort t = { field: «nope», itemField: «nope» }\n",
                "  by(field: «nope»)\n",
                "  by(«nope»)\n",
                "  return FieldError { field: email, item: «nope», message: «nope» }\n",
                "}\n",
                "union E = @field(email, «nope») A\n",
            ),
        )],
        &[
            nope(),
            nope(),
            nope(),
            nope(),
            nope(),
            nope(),
            nope(),
            nope(),
            unknown("nope", None),
        ],
    );
}

/// A field is written by its name alone: anything longer is an expression like any other.
#[test]
fn a_longer_expression_in_a_fields_place_is_looked_up() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "function List<FieldError> f() {\n",
                "  return [\n",
                "    FieldError { field: «nope».a, message: \"a\" },\n",
                "    FieldError { field: «nope»(), message: \"a\" },\n",
                "    FieldError { field: lines, itemField: «nope» ?? «nope», message: \"a\" },\n",
                "  ]\n",
                "}\n",
                "union E = @field(«nope».email, \"a\") A\n",
            ),
        )],
        &[
            unknown("nope", None),
            unknown_function("nope"),
            unknown("nope", None),
            unknown("nope", None),
            unknown("nope", None),
        ],
    );
}
