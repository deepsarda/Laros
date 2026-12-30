//! With one type left behind the `null`, the value is that type or `null`: a `(string | Customer)?` without its `string`
//! is a `Customer?` (Language specification → Expressions → is, rule 4).

use laros_diagnostics::BodyPart;
use laros_diagnostics::messages::{T010, T014, T025};

use super::VISITORS;
use super::what_is_recorded::left_of_matched_values;
use crate::narrowing::says;
use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`. A `Payer` is what a payment service gives: the id of a customer, or the customer.
const PAYERS: InProject<'static> = InProject {
    path: "lib/payers.lr",
    before: "\
record Customer { string id; string name }
union Payer = string | type Customer
record Payment { Payer? customer }
record Order { Payer payer }
record User { string name }
record Admin { string name }
record Guest { string name }
union Account = type User | type Admin
union Visitor = type User | type Admin | type Guest
union Actor = type Account | type Guest
union Side = Left(number at) | Right(string to)",
    ..VISITORS
};

#[test]
fn a_union_of_two_types_without_one_is_the_other_or_null() {
    PAYERS.assert_types(&[
        // It fits where that type fits.
        (
            "function Customer? work(Payer? payer) {\n  if (payer is string) { return null }\n  return payer\n}",
            &[
                "payer: Payer?",
                "payer is string: boolean",
                "null: Customer?",
                "payer: Customer?",
            ],
        ),
        (
            "function string? work(Payer? payer) { return if (payer is Customer) payer.id else payer }",
            &[
                "payer: Payer?",
                "payer is Customer: boolean",
                "payer: Customer",
                "payer.id: string",
                "payer: string?",
                "if (payer is Customer) payer.id else payer: string?",
            ],
        ),
        (
            "function string work(Payer? payer) {\n  if (payer is Customer) { return payer.name }\n  return payer ?? \"nobody\"\n}",
            &[
                "payer: Payer?",
                "payer is Customer: boolean",
                "payer: Customer",
                "payer.name: string",
                "payer: string?",
                "\"nobody\": string",
                "payer ?? \"nobody\": string",
            ],
        ),
        (
            "function string? work(Payer? payer) {\n  if (payer is string) { return payer }\n  return payer?.name\n}",
            &[
                "payer: Payer?",
                "payer is string: boolean",
                "payer: string",
                "payer: Customer?",
                "payer?.name: string?",
            ],
        ),
        (
            "function string work(Payer? payer) {\n  if (payer is string) { return payer }\n  return match (payer) { null => \"nobody\"; Customer one => one.name }\n}",
            &[
                "payer: Payer?",
                "payer is string: boolean",
                "payer: string",
                "payer: Customer?",
                "\"nobody\": string",
                "one: Customer",
                "one.name: string",
                "match (payer) { null => \"nobody\"; Customer one => one.name }: string",
            ],
        ),
        // The label of what was tested stays.
        (
            "function Pii<string>? work(Pii<Payer>? payer) { return if (payer is string) null else payer?.name }",
            &[
                "payer: Pii<Payer>?",
                "payer is string: boolean",
                "null: Pii<string>?",
                "payer: Pii<Customer>?",
                "payer?.name: Pii<string>?",
                "if (payer is string) null else payer?.name: Pii<string>?",
            ],
        ),
    ]);
}

#[test]
fn the_null_can_still_be_tested_and_so_can_each_type() {
    PAYERS.assert_right(&[
        "function string work(Payer? payer) {\n  if (payer is string) { return payer }\n  if (payer == null) { return \"\" }\n  return payer.name\n}",
        "function string work(Payer? payer) {\n  if (payer == null) { return \"\" }\n  if (payer is string) { return payer }\n  return payer.name\n}",
        "function Customer? work(Payer? payer) { return if (payer == null || payer is Customer) payer else null }",
        // Each type in turn.
        "function string work(Payer? payer) {\n  if (payer is string) { return payer }\n  if (payer is Customer) { return payer.name }\n  return \"nobody\"\n}",
        // A field that may be `null`, and one whose owner may be.
        "function Customer? work(Payment payment) { return if (payment.customer is string) null else payment.customer }",
        "function Customer? work(Order? order) { return if (order?.payer is string) null else order?.payer }",
        "function string work(Order? order) {\n  if (order?.payer is string || order == null) { return \"\" }\n  return order.payer.name\n}",
    ]);
    PAYERS.assert_mistakes(vec![
        (
            "function Customer work(Payer? payer, Customer other) {\n  if (payer is string) { return other }\n  return «payer»\n}",
            T010::MaybeNull { found: "Customer?" }.into(),
            "function Customer work(Payer? payer, Customer other) {\n  if (payer is string) { return other }\n  return payer ?? other\n}",
        ),
        (
            "function string work(Payer? payer) {\n  if (payer is string) { return payer }\n  return «match (payer) { Customer one => one.name }»\n}",
            T025::LeftOut {
                cases: "`null`",
                example: "null",
            }
            .into(),
            "function string work(Payer? payer) {\n  if (payer is string) { return payer }\n  return match (payer) { null => \"\"; Customer one => one.name }\n}",
        ),
    ]);
}

/// "A test that ran before never takes one of these away" (rule 1): the type without its `?`, or a union inside it.
#[test]
fn a_test_for_the_union_that_has_the_type_says_that_there_is_one() {
    PAYERS.assert_types(&[(
        "function string work(Visitor? who) {\n  if (who is Guest || who is Admin) { return \"\" }\n  if (who is Visitor) { return who.name }\n  return \"nobody\"\n}",
        &[
            "who: Visitor?",
            "who is Guest: boolean",
            "who: Visitor?",
            "who is Admin: boolean",
            "who is Guest || who is Admin: boolean",
            "\"\": string",
            "who: Visitor?",
            "who is Visitor: boolean",
            "who: User",
            "who.name: string",
            "\"nobody\": string",
        ],
    )]);
    PAYERS.assert_right(&[
        "function string work(Actor? who) {\n  if (who is Guest || who is User) { return \"\" }\n  if (who is Account) { return who.name }\n  return \"nobody\"\n}",
    ]);
}

/// "Tests add up": `null` or a `User` is a `User?`, and with an `Admin` as a third it's still one of the three.
#[test]
fn the_null_of_the_first_test_stays_beside_the_types_of_the_next_ones() {
    PAYERS.assert_types(&[(
        "function string? work(Visitor? who) { return if (who == null || who is User || who is Admin) who?.name else who.name }",
        &[
            "who: Visitor?",
            "null: Visitor?",
            "who == null: boolean",
            "who: Visitor",
            "who is User: boolean",
            "who == null || who is User: boolean",
            "who: Visitor",
            "who is Admin: boolean",
            "who == null || who is User || who is Admin: boolean",
            "who: Visitor?",
            "who?.name: string?",
            "who: Guest",
            "who.name: string",
            "if (who == null || who is User || who is Admin) who?.name else who.name: string?",
        ],
    )]);
    PAYERS.assert_mistakes(vec![(
        "function string work(Visitor? who) { return if (who == null || who is User || who is Admin) «who.name» else \"\" }",
        T014::NullableReceiver {
            inner: "Visitor",
            name: "name",
        }
        .into(),
        "function string work(Visitor? who) { return if (who is User || who is Admin) who.name else \"\" }",
    )]);
}

/// "Several: the value keeps its type."
#[test]
fn with_two_types_behind_the_null_it_stays_the_whole_union() {
    PAYERS.assert_types(&[
        (
            "function string? work(Visitor? who) {\n  if (who is Guest) { return null }\n  return who?.name\n}",
            &[
                "who: Visitor?",
                "who is Guest: boolean",
                "null: string?",
                "who: Visitor?",
                "who?.name: string?",
            ],
        ),
        // A union inside is one type, so without the `Guest` beside it, an `Account?` is left.
        (
            "function Account? work(Actor? who) {\n  if (who is Guest) { return null }\n  return who\n}",
            &[
                "who: Actor?",
                "who is Guest: boolean",
                "null: Account?",
                "who: Account?",
            ],
        ),
        // A new case has no type of its own.
        (
            "function string? work(Side? side) {\n  if (side is Left) { return null }\n  return side?.to\n}",
            &[
                "side: Side?",
                "side is Left: boolean",
                "null: string?",
                "side: Side?",
                "side?.to: string?",
            ],
        ),
    ]);
    PAYERS.assert_mistakes(vec![(
        "function Account? work(Visitor? who) {\n  if (who is Guest) { return null }\n  return «who»\n}",
        T010::Mismatch {
            found: "Visitor?",
            expected: "Account?",
        }
        .into(),
        "function Account? work(Visitor? who) {\n  if (who is Guest) { return null }\n  return match (who) { null => null; User u => u; Admin a => a }\n}",
    )]);
}

#[test]
fn the_type_that_is_left_has_all_of_its_cases() {
    PAYERS.assert_kept(
        BodyPart::Block,
        |db, types| says(&PAYERS, db, types),
        &[
            (
                "function string work(Payer? payer) {\n  if («payer is string») { return payer }\n  if («payer == null») { return \"\" }\n  return payer.name\n}",
                &[
                    "true: payer is string; false: payer is Customer?",
                    "true: payer is Customer? with null left; false: payer is Customer",
                ],
            ),
            // Down to a type inside the union inside.
            (
                "function string? work(Actor? who) {\n  if («who is User») { return null }\n  if («who is Guest») { return null }\n  return who?.name\n}",
                &[
                    "true: who is User; false: who is Actor? with null | Actor(Account(Admin) | Guest) left",
                    "true: who is Guest; false: who is Admin?",
                ],
            ),
        ],
    );
    PAYERS.assert_kept(
        BodyPart::Block,
        left_of_matched_values,
        &[(
            "function string work(Payer? payer) {\n  if (payer is string) { return payer }\n  return match (payer) { null => \"\"; Customer one => one.name }\n}",
            &[],
        )],
    );
}
