//! A package's object held as a record of yours, outside of `db/` (API reference → 7.3 → Building a package's object,
//! and receiving into your types): "a package's value fits a record of yours by its fields; a nullable field, or one
//! with a default, may be missing". What a database gives is in `rows_of_a_database`.

use laros_diagnostics::messages::T010;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::{STRIPE, mismatch};

/// Each record has some of the fields that Stripe's customer has.
pub(super) const BILLING: InProject<'static> = InProject {
    path: "lib/billing.server.lr",
    item: "bill",
    before: "\
import Stripe from \"stripe\"
newtype CustomerId(string)
record Address { string? city; string? country }
record Customer { string id; string? email; number balance }
record Contact { string id; string? name; string? nickname; number visits = 0 }
record Billed { string id; Address? address }
record Ticket { Customer customer; string subject }
record Numbered { CustomerId id; string? email }
record Named { string id; string name }
record Invited { string id; string invitedBy }
record Visited { Contact contact }
record Live { string id; @named(\"livemode\") boolean isLive }
union Payer = string | type Customer
record Dated { string id; Instant created }
function number owed(Customer customer) { return customer.balance }
Stripe stripe = Stripe(\"sk_test\")",
    after: "",
    beside: &[STRIPE],
    without_a_type: &[],
};

/// The types on the way to `stripe.customers.create({})?`.
const CREATED: [&str; 5] = [
    "stripe: Stripe",
    "stripe.customers: Stripe.CustomersResource",
    "{}: Stripe.CustomerCreateParams",
    "stripe.customers.create({}): Result<Stripe.Customer, JsError>",
    "stripe.customers.create({})?: Stripe.Customer",
];

#[test]
fn an_object_is_held_as_a_record_with_some_of_its_fields() {
    let created = |rest: &[&'static str]| [&CREATED[..], rest].concat();
    BILLING.assert_types(&[
        (
            "function Result<number, JsError> bill() { Customer customer = stripe.customers.create({})?\n return Ok(customer.balance) }",
            &created(&[
                "customer: Customer",
                "customer.balance: number",
                "Ok(customer.balance): Result<number, JsError>",
            ]),
        ),
        (
            "function Result<Customer, JsError> bill() { return Ok(stripe.customers.create({})?) }",
            &created(&["Ok(stripe.customers.create({})?): Result<Customer, JsError>"]),
        ),
        (
            "function Result<number, JsError> bill() { return Ok(owed(stripe.customers.create({})?)) }",
            &created(&[
                "owed(stripe.customers.create({})?): number",
                "Ok(owed(stripe.customers.create({})?)): Result<number, JsError>",
            ]),
        ),
        (
            "function Result<Ticket, JsError> bill() { return Ok(Ticket { customer: stripe.customers.create({})?, subject: \"Hi\" }) }",
            &created(&[
                "\"Hi\": string",
                "Ticket { customer: stripe.customers.create({})?, subject: \"Hi\" }: Ticket",
                "Ok(Ticket { customer: stripe.customers.create({})?, subject: \"Hi\" }): Result<Ticket, JsError>",
            ]),
        ),
        // The call as it is, whose throw is the function's own error.
        (
            "function Result<Customer, JsError> bill() { return stripe.customers.create({}) }",
            &CREATED[..4],
        ),
        // Stripe has no `nickname`, which may be `null`, and no `visits`, which has a default.
        (
            "function Contact bill(Stripe.Customer customer) { return customer }",
            &["customer: Stripe.Customer"],
        ),
        // Its address is an object of Stripe's too.
        (
            "function Billed bill(Stripe.Customer customer) { return customer }",
            &["customer: Stripe.Customer"],
        ),
        (
            "function string bill(Stripe.Customer customer) { Address? address = customer.address\n return address?.city ?? \"\" }",
            &[
                "customer: Stripe.Customer",
                "customer.address: Stripe.Address?",
                "address: Address?",
                "address?.city: string?",
                "\"\": string",
                "address?.city ?? \"\": string",
            ],
        ),
    ]);
}

/// Stripe's `customer` is its id or the object, and `null` before somebody has paid.
#[test]
fn a_union_of_the_package_is_held_as_one_of_yours() {
    BILLING.assert_types(&[(
        "function Payer? bill(Stripe.Checkout.Session session) { return session.customer }",
        &[
            "session: Stripe.Checkout.Session",
            "session.customer: string | Stripe.Customer?",
        ],
    )]);
}

/// So the id comes out of it with one test.
#[test]
fn a_union_of_the_package_without_the_object_is_the_id_or_null() {
    BILLING.assert_types(&[(
        "function string? bill(Stripe.Checkout.Session session) { return if (session.customer is Stripe.Customer) session.customer.id else session.customer }",
        &[
            "session: Stripe.Checkout.Session",
            "session.customer: string | Stripe.Customer?",
            "session.customer is Stripe.Customer: boolean",
            "session: Stripe.Checkout.Session",
            "session.customer: Stripe.Customer",
            "session.customer.id: string",
            "session: Stripe.Checkout.Session",
            "session.customer: string?",
            "if (session.customer is Stripe.Customer) session.customer.id else session.customer: string?",
        ],
    )]);
}

/// "A field is found by its outside name" (Language specification → Types → How a database call's value is read), so
/// a field of yours may have another name than Stripe's.
#[test]
fn a_field_is_found_by_its_name_outside_the_code() {
    BILLING.assert_types(&[(
        "function Live bill(Stripe.Customer customer) { return customer }",
        &["customer: Stripe.Customer"],
    )]);
}

/// "A list that comes out of a package is compared item by item instead: it's made anew on its way."
#[test]
fn a_list_goes_item_by_item() {
    const LISTED: [&str; 5] = [
        "stripe: Stripe",
        "stripe.customers: Stripe.CustomersResource",
        "stripe.customers.list(): Stripe.ApiList<Stripe.Customer>",
        "stripe.customers.list().data: Result<List<Stripe.Customer>, JsError>",
        "stripe.customers.list().data?: List<Stripe.Customer>",
    ];
    let listed = |rest: &[&'static str]| [&LISTED[..], rest].concat();
    BILLING.assert_types(&[
        (
            "function Result<List<Customer>, JsError> bill() { return Ok(stripe.customers.list().data?) }",
            &listed(&["Ok(stripe.customers.list().data?): Result<List<Customer>, JsError>"]),
        ),
        (
            "function Result<number, JsError> bill() { List<Customer> all = stripe.customers.list().data?\n return Ok(all.length) }",
            &listed(&[
                "all: List<Customer>",
                "all.length: number",
                "Ok(all.length): Result<number, JsError>",
            ]),
        ),
        (
            "function Result<number, JsError> bill() { mut number sum = 0\n for (Customer customer of stripe.customers.list().data?) { sum += owed(customer) }\n return Ok(sum) }",
            &[
                &["0: number"],
                &LISTED[..],
                &[
                    "sum: number",
                    "customer: Customer",
                    "owed(customer): number",
                    "sum: number",
                    "Ok(sum): Result<number, JsError>",
                ],
            ]
            .concat(),
        ),
        // As Stripe's own type it can still be sorted out first.
        (
            "function List<Customer> bill(List<Stripe.Customer> all) { return all.filter((Stripe.Customer c) => c.livemode) }",
            &[
                "all: List<Stripe.Customer>",
                "c: Stripe.Customer",
                "c.livemode: boolean",
                "(Stripe.Customer c) => c.livemode: (Stripe.Customer) => boolean",
                "all.filter((Stripe.Customer c) => c.livemode): List<Stripe.Customer>",
            ],
        ),
    ]);
}

#[test]
fn a_pattern_holds_an_object_as_the_type_it_writes() {
    BILLING.assert_types(&[(
        "function number bill() { return match (stripe.customers.create({})) { Ok(Customer customer) => customer.balance; Err(JsError e) => 0 } }",
        &[
            &CREATED[..4],
            &[
                "customer: Customer",
                "customer.balance: number",
                "0: number",
                "match (stripe.customers.create({})) { Ok(Customer customer) => customer.balance; Err(JsError e) => 0 }: number",
            ],
        ]
        .concat(),
    )]);
}

/// Search as in the guide (Guide → Modules and npm packages → A package call returns a Result).
#[test]
fn the_guides_search_holds_what_fuse_gives_as_its_own_hits() {
    let contacts = InProject {
        path: "contacts.lr",
        item: "search",
        before: "\
import Fuse from \"fuse.js\"
record Contact { string id; string name }
record Hit { Contact item }",
        after: "",
        beside: &[(".laros/npm/fuse.js.json", include_str!("fuse.js.json"))],
        without_a_type: &[],
    };
    contacts.assert_types(&[(
        "\
function Result<List<Contact>, JsError> search(List<Contact> contacts, string q) {
  Fuse<Contact> fuse = Fuse(contacts, { keys: [\"name\"] })?
  List<Hit> hits = fuse.search(q)?
  return Ok(hits.map((Hit h) => h.item))
}",
        &[
            "contacts: List<Contact>",
            "\"name\": string",
            "[\"name\"]: List<string>",
            "{ keys: [\"name\"] }: IFuseOptions",
            "Fuse(contacts, { keys: [\"name\"] }): Result<Fuse<Contact>, JsError>",
            "Fuse(contacts, { keys: [\"name\"] })?: Fuse<Contact>",
            "fuse: Fuse<Contact>",
            "q: string",
            "fuse.search(q): Result<List<FuseResult<Contact>>, JsError>",
            "fuse.search(q)?: List<FuseResult<Contact>>",
            "hits: List<Hit>",
            "h: Hit",
            "h.item: Contact",
            "(Hit h) => h.item: (Hit) => Contact",
            "hits.map((Hit h) => h.item): List<Contact>",
            "Ok(hits.map((Hit h) => h.item)): Result<List<Contact>, JsError>",
        ],
    )]);
}

fn differs(
    (from, field, found): (&'static str, &'static str, &'static str),
    (to, expected): (&'static str, &'static str),
) -> Says {
    T010::FieldDiffers {
        from,
        field,
        found,
        to,
        expected,
    }
    .into()
}

#[test]
fn a_field_that_does_not_fit_is_named_with_both_of_its_types() {
    let of_customer = "Stripe.Customer";
    BILLING.assert_mistakes(vec![
        // Outside of `db/`, nothing makes a newtype of a text.
        (
            "function Numbered bill(Stripe.Customer customer) { return «customer» }",
            differs((of_customer, "id", "string"), ("Numbered", "CustomerId")),
            "function Numbered bill(Stripe.Customer customer) { return Numbered { id: CustomerId(customer.id), email: customer.email } }",
        ),
        // Stripe's `name` may be `null`.
        (
            "function Named bill(Stripe.Customer customer) { return «customer» }",
            differs((of_customer, "name", "string?"), ("Named", "string")),
            "function Contact bill(Stripe.Customer customer) { return customer }",
        ),
        // It counts the seconds since 1970, and isn't a `Date`.
        (
            "function Dated bill(Stripe.Customer customer) { return «customer» }",
            differs((of_customer, "created", "number"), ("Dated", "Instant")),
            "function Dated bill(Stripe.Customer customer) { return Dated { id: customer.id, created: Instant.epoch + customer.created * 1s } }",
        ),
        // In a list, and in the place where the call stands.
        (
            "function Result<List<Named>, JsError> bill() { return Ok(«stripe.customers.list().data?») }",
            differs((of_customer, "name", "string?"), ("Named", "string")),
            "function Result<List<Contact>, JsError> bill() { return Ok(stripe.customers.list().data?) }",
        ),
        (
            "function Result<void, JsError> bill() { Named named = «stripe.customers.create({})?»\n log.info(\"made\", name: named.name)\n return Ok() }",
            differs((of_customer, "name", "string?"), ("Named", "string")),
            "function Result<void, JsError> bill() { Contact named = stripe.customers.create({})?\n log.info(\"made\", name: named.name)\n return Ok() }",
        ),
    ]);
}

#[test]
fn a_required_field_that_the_package_does_not_have_is_named() {
    let not_received = |to, field| -> Says {
        let from = "Stripe.Customer";
        T010::FieldNotReceived { to, field, from }.into()
    };
    BILLING.assert_mistakes(vec![
        (
            "function Invited bill(Stripe.Customer customer) { return «customer» }",
            not_received("Invited", "invitedBy"),
            "function Contact bill(Stripe.Customer customer) { return customer }",
        ),
        (
            "function number bill(List<Stripe.Customer> all) { List<Invited> invited = «all»\n return invited.length }",
            not_received("Invited", "invitedBy"),
            "function number bill(List<Stripe.Customer> all) { List<Contact> invited = all\n return invited.length }",
        ),
        // The record holds the customer, and isn't one.
        (
            "function Visited bill(Stripe.Customer customer) { return «customer» }",
            not_received("Visited", "contact"),
            "function Visited bill(Stripe.Customer customer) { return Visited { contact: customer } }",
        ),
    ]);
}

/// A message holds its thread, and the thread its latest message, so whether one fits asks about itself. `Thread` would
/// fit `NumberedThread` if `Message` fitted `Numbered`, which it doesn't: its `id` is a text. So it doesn't fit `Named`
/// either, which has the right `id` and the same thread.
#[test]
fn records_that_hold_each_other_fit_only_if_each_of_them_does() {
    let kit = r#"{"exports": {".": {"Message": {"type": {"named": {"name": "Message"}}}}}, "types": {
        "Message": {"fields": [{"name": "thread", "type": {"named": {"name": "Thread"}}}, {"name": "id", "type": "string"}]},
        "Thread": {"fields": [{"name": "latest", "type": {"named": {"name": "Message"}}}]}}}"#;
    let chat = InProject {
        path: "lib/chat.lr",
        item: "received",
        before: "\
import { Message } from \"chat-kit\"
record Numbered { NumberedThread thread; number id }
record NumberedThread { Numbered? latest }
record Named { NumberedThread thread; string id }
record Mine { MyThread thread; string id }
record MyThread { Mine? latest }
record Counted { MyThread thread; number id }
union Misread = type Numbered | type Named
union Read = type Counted | type Mine",
        after: "",
        beside: &[(".laros/npm/chat-kit.json", kit)],
        without_a_type: &[],
    };
    chat.assert_types(&[(
        "function Read received(Message message) { return message }",
        &["message: Message"],
    )]);
    chat.assert_mistakes(vec![(
        "function Misread received(Message message) { return «message» }",
        mismatch("Message", "Misread"),
        "function Read received(Message message) { return message }",
    )]);
}
