//! `OrderError.Expired x = Expired`: "A type of your own never has a dot" (Language specification → Types → Writing
//! types, rule 6), so a case of a union is no type, as a member of an `enum` is in TypeScript.
//!
//! - `in_an_arm.rs`: `Slow x => …`, where the case stands in front of a name.
//! - `of_a_package.rs`: `Size.Small`, where `Size` is a union of a package.
//! - `other_names_behind_a_dot.rs`: `Money<Currency.Usd>` and `User.Name`, where it's no case.

mod in_an_arm;
mod of_a_package;
mod other_names_behind_a_dot;

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F034, T002, T003};

use crate::programs::does_not_fit;
use crate::rows_in_a_project::{InProject, assert_files};

const PATH: &str = "lib/a.lr";
const TYPES: &str = "\
union OrderError = Expired | Lost
union LoadError = Slow(number ms) | Broken
union PayError = type OrderError | type LoadError
union Box<T> = Has(T value) | Lacks
";

fn a_case(name: &str, union: &str) -> Message {
    T002::Case { name, union }.into()
}

/// Checks files with the others `beside` each: what's said at the marks, or a right one without a mark.
#[track_caller]
fn assert_texts(beside: &[(&str, &str)], rows: &[(String, Vec<Message>)]) {
    let rows = rows.iter();
    let files = rows.map(|(text, says)| (PATH, text.as_str(), says.clone()));
    assert_files(beside, files.collect());
}

/// The same for lines behind the [`TYPES`].
#[track_caller]
fn assert_lines(rows: Vec<(String, Vec<Message>)>) {
    let rows = rows.into_iter();
    let files: Vec<_> = rows
        .map(|(line, says)| (format!("{TYPES}{line}\n"), says))
        .collect();
    assert_texts(&[], &files);
}

/// Checks each `line` with a case for its `HERE`, which has the one error, and with the type that the error shows.
#[track_caller]
fn assert_a_type_goes_in(lines: &[&str], case: &str, ty: &str) {
    let rows = lines.iter().flat_map(|line| {
        let wrong = line.replace("HERE", &format!("«{case}»"));
        [
            (wrong, vec![a_case(case, ty)]),
            (line.replace("HERE", ty), vec![]),
        ]
    });
    assert_lines(rows.collect());
}

#[test]
fn a_case_is_no_type_in_each_place_where_one_goes() {
    let lines = [
        "function void show(OrderError e) { HERE x = e }",
        "function void show() { HERE? x = null }",
        "function void show(OrderError e) { List<HERE> x = [e] }",
        // What such a name is used for has no error of its own.
        "function void show(HERE x) { if (x == Expired) { log.info(\"seen\") } }",
        "function HERE show(OrderError e) { return e }",
        "function Result<void, HERE> show(OrderError e) { return Err(e) }",
        "function List<boolean> show(List<OrderError> all) { return all.map((HERE x) => x == Expired) }",
        "function boolean show(string text) { return json.parse<HERE>(text) is Ok }",
        "function void show(List<OrderError> all) { for (HERE x of all) { log.info(\"seen\") } }",
        "function void show((HERE) => string text) { log.info(\"seen\") }",
        "record Order { HERE why }",
        "union Refused = Of(HERE why) | Open",
        "union Refused = type HERE | Open",
        "newtype Why(HERE)",
    ];
    assert_a_type_goes_in(&lines, "OrderError.Expired", "OrderError");
    assert_a_type_goes_in(
        &["function void show(HERE x) { log.info(\"seen\") }"],
        "LoadError.Slow",
        "LoadError",
    );
    // The library's unions are no different.
    assert_a_type_goes_in(
        &["function void show(HERE day) { log.info(\"seen\") }"],
        "Weekday.Monday",
        "Weekday",
    );
}

/// What's in front of the dot is a union with a type of its own behind it.
#[test]
fn a_case_of_a_union_with_a_type_parameter_shows_the_union() {
    assert_lines(vec![
        (
            "function void show(«Box.Has<number>» x) { log.info(\"seen\") }".into(),
            vec![a_case("Box.Has", "Box")],
        ),
        (
            "function void show(Box<number> x) { log.info(\"seen\") }".into(),
            vec![],
        ),
        (
            "function void show(«RequestError.App» x) { log.info(\"seen\") }".into(),
            vec![a_case("RequestError.App", "RequestError")],
        ),
        (
            "function void show(RequestError<OrderError> x) { log.info(\"seen\") }".into(),
            vec![],
        ),
        // Without the `type`, where a new case would go.
        (
            "union Refused = «OrderError.Expired» | Open".into(),
            vec![a_case("OrderError.Expired", "OrderError")],
        ),
    ]);
}

#[test]
fn a_union_from_another_file_is_shown_by_the_name_that_it_has_here() {
    let beside = [("lib/docs.lr", "union DocError = Torn | Gone\n")];
    let rows = [
        (
            "import { DocError } from \"./docs\"",
            "«DocError.Torn»",
            vec![a_case("DocError.Torn", "DocError")],
        ),
        ("import { DocError } from \"./docs\"", "DocError", vec![]),
        (
            "import { DocError as Doc } from \"./docs\"",
            "«Doc.Torn»",
            vec![a_case("Doc.Torn", "Doc")],
        ),
        ("import { DocError as Doc } from \"./docs\"", "Doc", vec![]),
    ];
    let files = rows.map(|(import, ty, says)| {
        (
            format!("{import}\nfunction void show({ty} x) {{ log.info(\"seen\") }}\n"),
            says,
        )
    });
    assert_texts(&beside, &files);
}

/// In front of a case, the union's name is right wherever a case or a value goes.
#[test]
fn a_case_with_its_unions_name_in_front_is_right_as_a_value_and_behind_an_is() {
    let right = [
        "function boolean show(OrderError one) { return one is OrderError.Expired }",
        "function boolean show(OrderError one) { return one == OrderError.Expired }",
        "function OrderError show() { return OrderError.Expired }",
        // A union's own name in an arm is a type, and has a name behind it.
        "function string show(PayError pay) { return match (pay) { OrderError o => \"a\"; LoadError l => \"b\" } }",
    ];
    assert_lines(right.map(|line| (line.into(), vec![])).into());
}

/// "A dotted name is a type from an npm package or from `dom`", also one that a binding file hands on.
#[test]
fn a_type_of_a_package_or_of_dom_has_a_dot() {
    let without_saved_types = InProject {
        path: PATH,
        item: "show",
        before: "import Stripe from \"stripe\"",
        after: "",
        beside: &[],
        without_a_type: &[],
    };
    without_saved_types.assert_right(&[
        "function void show(Stripe.Customer c, Stripe.Checkout.Session s) { log.info(\"seen\") }",
        "function void show(dom.HTMLCanvasElement e, List<dom.Event> all) { log.info(\"seen\") }",
    ]);
    let with_saved_types = InProject {
        beside: &[(
            ".laros/npm/stripe.json",
            include_str!("../packages/stripe.json"),
        )],
        ..without_saved_types
    };
    with_saved_types.assert_types(&[(
        "function string show(Stripe.Customer c) { return c.id }",
        &["c: Stripe.Customer", "c.id: string"],
    )]);
    let of_a_binding_file = InProject {
        before: "import * as shop from \"~/bindings/shop.ts\"",
        beside: &[(
            "bindings/shop.ts",
            "export interface Order { id: string }\n",
        )],
        ..without_saved_types
    };
    of_a_binding_file.assert_mistakes(vec![(
        "function number show(shop.Order o) { return «o.id» }",
        does_not_fit("string", "number").into(),
        "function string show(shop.Order o) { return o.id }",
    )]);
}

#[test]
fn another_dotted_name_that_is_no_type_keeps_what_is_said_about_it() {
    let behind_an_import: Message = F034::BehindAnImport {
        name: "DocError",
        path: "./docs",
    }
    .into();
    let import = "import * as docs from \"./docs\"\nfunction void show(";
    let rest = " e) { log.info(\"seen\") }\n";
    let whole = format!("{import}«docs.DocError»{rest}");
    let with_a_case = format!("{import}«docs.DocError».Torn{rest}");
    assert_files(
        &[("lib/docs.lr", "union DocError = Torn | Gone\n")],
        vec![
            (PATH, &whole, vec![behind_an_import.clone()]),
            (PATH, &with_a_case, vec![behind_an_import]),
        ],
    );
    let where_line =
        "function void show<T>(T value) where T is «OrderError.Expired» { log.info(\"seen\") }";
    let no_interface = T003::NotAnInterface { name: "Expired" };
    assert_lines(vec![(where_line.into(), vec![no_interface.into()])]);
}
