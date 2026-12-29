//! What a cookie holds and how it's set (API reference → 6.3 Cookies): `value`, which is `null` where there's none, `set`
//! and `clear`.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T015, T016};

use crate::rows_in_a_project::InProject;

use super::{foreign_member, may_be_null, mismatch, missing_argument, near_member, no_member};

const COOKIES: &str = "\
union Density = Roomy | Tight
newtype CartId(string)
record Consent { boolean ads; PlainDate given }

@keepAtSignOut @maxAge(365d)
cookie Density density
@maxAge(30d)
cookie CartId cartId
@maxAge(90d)
cookie Consent consent
";

/// The answer behind each row, with its types.
const ANSWER: &str = "  return Shopper { isNew: true }\n}\n";
const ANSWER_TYPES: [&str; 2] = ["true: boolean", "Shopper { isNew: true }: Shopper"];

/// A function of a server file that has the cookies in front of it: `before` ends with its header.
fn server<'a>(item: &'a str, before: &'a str, after: &'a str) -> InProject<'a> {
    InProject {
        path: "shop/shopper.server.lr",
        item,
        before,
        after,
        beside: &[],
        without_a_type: &[
            "density",
            "cartId",
            "consent",
            "currency",
            "favourite",
            "CartId",
            "log",
        ],
    }
}

#[test]
fn a_cookies_value_may_be_null() {
    let before = format!(
        "{COOKIES}record Shopper {{ boolean isNew }}\n\n@provides\nfunction Shopper shopper() {{"
    );
    let provider = server("shopper", &before, ANSWER);
    let rows: [(&str, &[&str]); 5] = [
        (
            "Density? chosen = density.value",
            &["density.value: Density?"],
        ),
        (
            "Density chosen = density.value ?? Roomy",
            &[
                "density.value: Density?",
                "Roomy: Density",
                "density.value ?? Roomy: Density",
            ],
        ),
        (
            "string? id = cartId.value?.value",
            &["cartId.value: CartId?", "cartId.value?.value: string?"],
        ),
        (
            "boolean ads = consent.value?.ads ?? false",
            &[
                "consent.value: Consent?",
                "consent.value?.ads: boolean?",
                "false: boolean",
                "consent.value?.ads ?? false: boolean",
            ],
        ),
        (
            "Consent? given = consent.value\nif (given != null) { log.info(\"asked\", ads: given.ads) }",
            &[
                "consent.value: Consent?",
                "given: Consent?",
                "null: Consent?",
                "given != null: boolean",
                "\"asked\": string",
                "given: Consent",
                "given.ads: boolean",
                "log.info(\"asked\", ads: given.ads): void",
            ],
        ),
    ];
    let rows = rows.map(|(row, types)| (row, [types, &ANSWER_TYPES].concat()));
    provider.assert_types(&rows.each_ref().map(|(row, types)| (*row, &types[..])));
    provider.assert_mistakes(vec![
            (
                "Density chosen = «density.value»",
                mismatch("Density?", "Density"),
                "Density chosen = density.value ?? Roomy",
            ),
            (
                "boolean ads = «consent.value.ads»",
                may_be_null("Consent", "ads"),
                "boolean ads = consent.value?.ads ?? false",
            ),
            // A test says nothing about the cookie, only about a constant that holds its value.
            (
                "if (consent.value != null) { log.info(\"asked\", ads: «consent.value.ads») }",
                may_be_null("Consent", "ads"),
                "Consent? given = consent.value\nif (given != null) { log.info(\"asked\", ads: given.ads) }",
            ),
            (
                "CartId? cart = «density.value»",
                mismatch("Density?", "CartId?"),
                "CartId? cart = cartId.value",
            ),
            // As in `cookies().get("density")`.
            (
                "Density? chosen = «density.get»()",
                foreign_member("density", "get", "value"),
                "Density? chosen = density.value",
            ),
            (
                "Density? chosen = «density.current»",
                no_member("density", "current"),
                "Density? chosen = density.value",
            ),
            (
                "Density? chosen = «density.valeu»",
                near_member("density", "valeu", "value"),
                "Density? chosen = density.value",
            ),
        ]);
}

#[test]
fn an_exposed_function_sets_and_clears_a_cookie() {
    let before = format!("{COOKIES}\n@public\nexpose function void choose(Density next) {{");
    let exposed = server("choose", &before, "}\n");
    exposed.assert_types(&[
        (
            "density.set(next)",
            &["next: Density", "density.set(next): void"],
        ),
        (
            "density.set(Tight)",
            &["Tight: Density", "density.set(Tight): void"],
        ),
        (
            "cartId.set(CartId(\"c1\"))",
            &[
                "\"c1\": string",
                "CartId(\"c1\"): CartId",
                "cartId.set(CartId(\"c1\")): void",
            ],
        ),
        ("cartId.clear()", &["cartId.clear(): void"]),
    ]);
    exposed.assert_mistakes(vec![
        (
            "«density.value» = next",
            T016::NotAField { name: "value" }.into(),
            "density.set(next)",
        ),
        (
            "«cartId.delete»()",
            foreign_member("cartId", "delete", "clear"),
            "cartId.clear()",
        ),
        (
            "«cartId.remove»()",
            foreign_member("cartId", "remove", "clear"),
            "cartId.clear()",
        ),
        (
            "density.set(«1»)",
            mismatch("number", "Density"),
            "density.set(Tight)",
        ),
        // The value inside a newtype isn't one.
        (
            "cartId.set(«\"c1\"»)",
            mismatch("string", "CartId"),
            "cartId.set(CartId(\"c1\"))",
        ),
        // Another cookie's value.
        (
            "cartId.set(«next»)",
            mismatch("Density", "CartId"),
            "density.set(next)",
        ),
        (
            "«density.set()»",
            missing_argument("set", "value"),
            "density.set(next)",
        ),
        (
            "«cartId.clear(next)»",
            T015::WrongArgCount {
                callee: "clear",
                expected: "0 arguments",
                found: Arg::Count(1),
            }
            .into(),
            "cartId.clear()",
        ),
    ]);
}

/// The example of 6.3 itself. A bare `Inr` is a `Currency` where one is expected (Language specification → Types → Money
/// and Currency, rule 2).
#[test]
fn a_cookie_holds_a_currency() {
    let provider = server(
        "shopper",
        "\
@keepAtSignOut @maxAge(365d)
cookie Currency currency
record Shopper { Currency currency }

@provides
function Shopper shopper() {",
        "}\n",
    );
    provider.assert_types(&[(
        "return Shopper { currency: currency.value ?? Inr }",
        &[
            "currency.value: Currency?",
            "Inr: Inr",
            "currency.value ?? Inr: Currency",
            "Shopper { currency: currency.value ?? Inr }: Shopper",
        ],
    )]);
    let exposed = server(
        "chooseCurrency",
        "\
@keepAtSignOut @maxAge(365d)
cookie Currency currency

@public
expose function void chooseCurrency(Currency c) {",
        "}\n",
    );
    exposed.assert_types(&[
        ("currency.set(c)", &["c: Currency", "currency.set(c): void"]),
        (
            "currency.set(Usd)",
            &["Usd: Usd", "currency.set(Usd): void"],
        ),
    ]);
}

/// `Cookie` isn't a name of Laros, so a bakery may use it, also as what a cookie holds.
#[test]
fn a_projects_own_record_can_be_called_cookie() {
    let bakery = server(
        "shopper",
        "\
record Cookie { string name; number grams }
record Shopper { boolean isNew }

@maxAge(30d)
cookie Cookie favourite

@provides
function Shopper shopper() {",
        ANSWER,
    );
    let rows: [(&str, &[&str]); 3] = [
        (
            "Cookie? last = favourite.value",
            &["favourite.value: Cookie?"],
        ),
        (
            "number? grams = favourite.value?.grams",
            &[
                "favourite.value: Cookie?",
                "favourite.value?.grams: number?",
            ],
        ),
        (
            "Cookie oat = Cookie { name: \"Oat\", grams: 20 }\nfavourite.set(oat)",
            &[
                "\"Oat\": string",
                "20: number",
                "Cookie { name: \"Oat\", grams: 20 }: Cookie",
                "oat: Cookie",
                "favourite.set(oat): void",
            ],
        ),
    ];
    let rows = rows.map(|(row, types)| (row, [types, &ANSWER_TYPES].concat()));
    bakery.assert_types(&rows.each_ref().map(|(row, types)| (*row, &types[..])));
    // The record has only its own fields.
    bakery.assert_mistakes(vec![(
        "Cookie oat = Cookie { name: \"Oat\", grams: 20 }\nstring name = «oat.value»",
        no_member("Cookie", "value"),
        "Cookie oat = Cookie { name: \"Oat\", grams: 20 }\nstring name = oat.name",
    )]);
}
