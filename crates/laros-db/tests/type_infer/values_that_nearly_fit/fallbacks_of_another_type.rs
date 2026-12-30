//! `string shown = stock ?? "none"`, where `stock` is a `number?`: the word behind the `??` fits, and the number in
//! front of it doesn't. Where any text may stand, "each is written as text by itself" (Language specification → Types →
//! The expected type, rule 3), so the whole of it goes in a text.

use laros_diagnostics::messages::T010;

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`.
const STOCK: InProject<'static> = InProject {
    path: "lib/stock.lr",
    item: "work",
    before: "\
record Product { string name; string? nickname; number? stock; PlainDate? due }
function string shout(string text) { return text.toUpperCase() }",
    after: "",
    beside: &[],
    without_a_type: &[],
};

fn number_for_text(value: &str) -> Says {
    T010::NumberForTextFallback { value }.into()
}

#[test]
fn a_number_or_a_word_goes_in_a_text_as_a_whole() {
    STOCK.assert_mistakes(vec![
        (
            "function string work(Product p) {\n  string shown = «p.stock» ?? \"none\"\n  return shown\n}",
            number_for_text("p.stock ?? \"none\""),
            "function string work(Product p) {\n  string shown = \"@{p.stock ?? \"none\"}\"\n  return shown\n}",
        ),
        (
            "function string work(Product p) { return «p.stock» ?? \"none\" }",
            number_for_text("p.stock ?? \"none\""),
            "function string work(Product p) { return \"@{p.stock ?? \"none\"}\" }",
        ),
        (
            "function string work(List<number> sizes) { return shout(«sizes[0]» ?? \"none\") }",
            number_for_text("sizes[0] ?? \"none\""),
            "function string work(List<number> sizes) { return shout(\"@{sizes[0] ?? \"none\"}\") }",
        ),
    ]);
}

#[test]
fn other_values_around_a_fallback_have_the_general_sentence() {
    STOCK.assert_mistakes(vec![
        (
            "function string work(Product p) { return «p.due» ?? \"never\" }",
            does_not_fit("PlainDate", "string").into(),
            "function string work(Product p) { return if (p.due != null) format.date(p.due) else \"never\" }",
        ),
        // What's behind the `??` isn't written out here, and it could be `null` as well.
        (
            "function string work(Product p) { return «p.stock» ?? p.name }",
            T010::Mismatch {
                found: "number",
                expected: "string",
            }
            .into(),
            "function string work(Product p) { return \"@{p.stock ?? p.name}\" }",
        ),
        // The other way around, no text makes a number of it.
        (
            "function number work(Product p) { return «p.nickname» ?? 0 }",
            T010::Mismatch {
                found: "string",
                expected: "number",
            }
            .into(),
            "function number work(Product p) { return p.nickname?.length ?? 0 }",
        ),
    ]);
}

#[test]
fn a_fallback_of_the_same_type_fits() {
    STOCK.assert_types(&[
        (
            "function string work(Product p) {\n  string shown = p.nickname ?? \"none\"\n  return shown\n}",
            &[
                "p: Product",
                "p.nickname: string?",
                "\"none\": string",
                "p.nickname ?? \"none\": string",
                "shown: string",
            ],
        ),
        (
            "function number work(Product p) {\n  number left = p.stock ?? 0\n  return left\n}",
            &[
                "p: Product",
                "p.stock: number?",
                "0: number",
                "p.stock ?? 0: number",
                "left: number",
            ],
        ),
    ]);
}
