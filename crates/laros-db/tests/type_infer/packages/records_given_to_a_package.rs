//! A record of yours where a package expects an object (API reference → 7.3 → Building a package's object): it "fits
//! only when it has every required field and no field the type doesn't declare: Stripe and OpenAI refuse parameters they
//! don't know".

use laros_diagnostics::messages::T010;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::{DRAW, LEAFLET, STRIPE};

pub(super) const PAYING: InProject<'static> = InProject {
    path: "lib/paying.server.lr",
    item: "pay",
    before: "\
import Stripe from \"stripe\"
record Home { string? city; string? country }
record Signup { string email; string? name }
record Settler { string email; Home? address }
record Subscriber { string email; boolean newsletter }
record Lead { Pii<string> email }
record Line { string price; number quantity }
record Item { string price; number count }
record Cart { @named(\"line_items\") List<Line> lines }
record Payout { string destination; string currency; number amount }
record Bare { string destination; number amount }
record InMoney { string destination; Currency currency }
record Maybe { string destination; string? currency }
Stripe stripe = Stripe(\"sk_test\")",
    after: "",
    beside: &[STRIPE],
    without_a_type: &[],
};

const CUSTOMERS: [&str; 2] = [
    "stripe: Stripe",
    "stripe.customers: Stripe.CustomersResource",
];
const SESSIONS: [&str; 3] = [
    "stripe: Stripe",
    "stripe.checkout: Stripe.CheckoutResource",
    "stripe.checkout.sessions: Stripe.Checkout.SessionsResource",
];

#[test]
fn a_record_with_only_the_fields_of_the_package_is_given_as_it_is() {
    let customers = |rest: &[&'static str]| [&CUSTOMERS[..], rest].concat();
    PAYING.assert_types(&[
        (
            "function Result<Stripe.Customer, JsError> pay(Signup signup) { return stripe.customers.create(signup) }",
            &customers(&[
                "signup: Signup",
                "stripe.customers.create(signup): Result<Stripe.Customer, JsError>",
            ]),
        ),
        // Where the parameter may be left out.
        (
            "function Result<Stripe.Customer, JsError> pay(string id, Lead lead) { return stripe.customers.update(id, { email: lead.email.reveal(\"Stripe sends the bill\") }) }",
            &customers(&[
                "id: string",
                "lead: Lead",
                "lead.email: Pii<string>",
                "\"Stripe sends the bill\": string",
                "lead.email.reveal(\"Stripe sends the bill\"): string",
                "{ email: lead.email.reveal(\"Stripe sends the bill\") }: Stripe.CustomerUpdateParams",
                "stripe.customers.update(id, { email: lead.email.reveal(\"Stripe sends the bill\") }): Result<Stripe.Customer, JsError>",
            ]),
        ),
        // A record in it stands for an object of Stripe's too.
        (
            "function Result<Stripe.Customer, JsError> pay(Settler settler) { return stripe.customers.create(settler) }",
            &customers(&[
                "settler: Settler",
                "stripe.customers.create(settler): Result<Stripe.Customer, JsError>",
            ]),
        ),
        (
            "function Stripe.TransferCreateParams pay(Payout payout) { return payout }",
            &["payout: Payout"],
        ),
    ]);
}

#[test]
fn a_list_of_records_is_given_item_by_item() {
    let sessions = |rest: &[&'static str]| [&SESSIONS[..], rest].concat();
    PAYING.assert_types(&[
        (
            "function Result<Stripe.Checkout.Session, JsError> pay(List<Line> lines) { return stripe.checkout.sessions.create({ line_items: lines }) }",
            &sessions(&[
                "lines: List<Line>",
                "{ line_items: lines }: Stripe.Checkout.SessionCreateParams",
                "stripe.checkout.sessions.create({ line_items: lines }): Result<Stripe.Checkout.Session, JsError>",
            ]),
        ),
        (
            "function Result<Stripe.Checkout.Session, JsError> pay(Line line) { return stripe.checkout.sessions.create({ line_items: [line] }) }",
            &sessions(&[
                "line: Line",
                "[line]: List<Stripe.Checkout.SessionCreateParams.LineItem>",
                "{ line_items: [line] }: Stripe.Checkout.SessionCreateParams",
                "stripe.checkout.sessions.create({ line_items: [line] }): Result<Stripe.Checkout.Session, JsError>",
            ]),
        ),
    ]);
}

/// Under its name outside the code, `lines` is Stripe's `line_items`.
#[test]
fn a_field_with_another_name_outside_the_code_is_given_under_that_one() {
    PAYING.assert_types(&[(
        "function Result<Stripe.Checkout.Session, JsError> pay(Cart cart) { return stripe.checkout.sessions.create(cart) }",
        &[
            &SESSIONS[..],
            &[
                "cart: Cart",
                "stripe.checkout.sessions.create(cart): Result<Stripe.Checkout.Session, JsError>",
            ],
        ]
        .concat(),
    )]);
}

/// Leaflet's `setView` takes a `LatLng`, a literal with its two numbers, or a list of them.
#[test]
fn a_record_is_the_one_object_of_a_union_that_it_fits() {
    let places = InProject {
        before: "\
import { Map } from \"leaflet\"
record Place { number lat; number lng }",
        beside: &[LEAFLET],
        ..DRAW
    };
    places.assert_types(&[(
        "function Result<Map, JsError> draw(Map map, Place place) { return map.setView(place, 13) }",
        &[
            "map: Map",
            "place: Place",
            "13: number",
            "map.setView(place, 13): Result<Map, JsError>",
        ],
    )]);
}

#[test]
fn a_field_that_the_package_does_not_take_is_named() {
    let not_taken = |to, field, from| -> Says { T010::FieldNotTaken { to, field, from }.into() };
    PAYING.assert_mistakes(vec![
        (
            "function Result<Stripe.Customer, JsError> pay(Subscriber who) { return stripe.customers.create(«who») }",
            not_taken("Stripe.CustomerCreateParams", "newsletter", "Subscriber"),
            "function Result<Stripe.Customer, JsError> pay(Subscriber who) { return stripe.customers.create({ email: who.email }) }",
        ),
        (
            "function Result<Stripe.Checkout.Session, JsError> pay(List<Item> items) { return stripe.checkout.sessions.create({ line_items: «items» }) }",
            not_taken(
                "Stripe.Checkout.SessionCreateParams.LineItem",
                "count",
                "Item",
            ),
            "function Result<Stripe.Checkout.Session, JsError> pay(List<Item> items) { return stripe.checkout.sessions.create({ line_items: items.map((Item i) => { price: i.price, quantity: i.count }) }) }",
        ),
    ]);
}

#[test]
fn a_required_field_that_the_record_does_not_have_is_named() {
    PAYING.assert_mistakes(vec![(
        "function Result<Stripe.Transfer, JsError> pay(Bare payout) { return stripe.transfers.create(«payout») }",
        T010::FieldNotGiven {
            to: "Stripe.TransferCreateParams",
            field: "currency",
            from: "Bare",
        }
        .into(),
        "function Result<Stripe.Transfer, JsError> pay(Payout payout) { return stripe.transfers.create(payout) }",
    )]);
}

#[test]
fn a_field_of_another_type_is_named_with_both_types() {
    let currency = |from, found| -> Says {
        T010::FieldDiffers {
            from,
            field: "currency",
            found,
            to: "Stripe.TransferCreateParams",
            expected: "string",
        }
        .into()
    };
    PAYING.assert_mistakes(vec![
        (
            "function Result<Stripe.Transfer, JsError> pay(InMoney payout) { return stripe.transfers.create(«payout») }",
            currency("InMoney", "Currency"),
            "function Result<Stripe.Transfer, JsError> pay(InMoney payout) { return stripe.transfers.create({ destination: payout.destination, currency: payout.currency.code }) }",
        ),
        (
            "function Result<Stripe.Transfer, JsError> pay(Maybe payout) { return stripe.transfers.create(«payout») }",
            currency("Maybe", "string?"),
            "function Result<Stripe.Transfer, JsError> pay(Maybe payout) { return stripe.transfers.create({ destination: payout.destination, currency: payout.currency ?? \"inr\" }) }",
        ),
    ]);
}

/// "A `Pii` or a `Password` needs `reveal` with a reason", also in a record.
#[test]
fn a_record_with_personal_data_in_it_is_not_given_as_it_is() {
    PAYING.assert_mistakes(vec![(
        "function Result<Stripe.Customer, JsError> pay(Lead lead) { return stripe.customers.create(«lead») }",
        T010::LabelInside {
            ty: "Lead",
            label: "Pii<string>",
            field: "email",
        }
        .into(),
        "function Result<Stripe.Customer, JsError> pay(Lead lead) { return stripe.customers.create({ email: lead.email.reveal(\"Stripe sends the bill\") }) }",
    )]);
}
