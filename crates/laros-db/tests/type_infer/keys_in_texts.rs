//! The lint `keyInSource`: a text that looks like a live key of a well-known service (API reference → 20.3 Diagnostics,
//! Lints). No text in here is a key: each has one letter again and again behind the start that gives it away, as often as
//! its shape asks for.

use laros_db::shown_diagnostics;
use laros_diagnostics::Message;
use laros_diagnostics::messages::{L003, T010};

use crate::withdrawn_currencies::assert_files;
use crate::{RenderedDiag, fp, make_db, render_diags};

const LR: &str = "lib/a.lr";
const STRIPE: &str = "sk_live_aaaaaaaa";

/// What's said of a text that looks like `key`.
fn looks_like(key: &'static str) -> Message {
    L003 { key }.into()
}

/// The shortest text of each shape, with what it looks like.
fn shapes() -> [(String, &'static str); 5] {
    [
        (STRIPE.to_owned(), "a live Stripe key"),
        ("rk_live_aaaaaaaa".to_owned(), "a live Stripe key"),
        (format!("AKIA{}", "A".repeat(16)), "an AWS access key"),
        (format!("ghp_{}", "a".repeat(36)), "a GitHub token"),
        (format!("github_pat_{}", "a".repeat(22)), "a GitHub token"),
    ]
}

/// Checks files at `path`: one warning about a live Stripe key for each `«…»`.
fn assert_stripe_keys(rows: &[(&str, String)]) {
    let rows = rows.iter().map(|(path, marked)| {
        let count = marked.matches('«').count();
        let says = (0..count).map(|_| looks_like("a live Stripe key"));
        (*path, marked.as_str(), says.collect())
    });
    assert_files(rows.collect());
}

/// Checks constants, each with the text of a row. None of them has a warning.
fn assert_no_key(texts: &[String]) {
    let files: Vec<_> = texts
        .iter()
        .map(|text| format!("string text = \"{text}\"\n"))
        .collect();
    assert_files(files.iter().map(|it| (LR, it.as_str(), vec![])).collect());
}

#[test]
fn a_text_with_the_shape_of_a_live_key_has_a_warning() {
    let rows = shapes().map(|(text, key)| (format!("string text = «\"{text}\"»\n"), key));
    let rows = rows
        .iter()
        .map(|(row, key)| (LR, row.as_str(), vec![looks_like(key)]));
    assert_files(rows.collect());
}

#[test]
fn a_text_that_is_one_letter_too_short_has_none() {
    assert_no_key(&shapes().map(|(mut text, _)| {
        text.pop();
        text
    }));
}

/// "A test key (`sk_test_…`), and a publishable key meant for the browser (`pk_live_…`): neither is a live secret."
#[test]
fn a_key_for_tests_and_one_for_the_browser_have_no_warning() {
    let starts = ["sk_test_", "rk_test_", "pk_test_", "pk_live_"];
    assert_no_key(&starts.map(|start| format!("{start}{}", "a".repeat(24))));
}

/// `task_live_…` has `sk_live_…` in it, and is an id like any other.
#[test]
fn a_start_in_the_middle_of_a_word_is_no_key() {
    assert_no_key(&[
        format!("ta{STRIPE}"),
        format!("ta_{STRIPE}"),
        format!("1{STRIPE}"),
        format!("BAKIA{}", "A".repeat(16)),
        "sk_live_ and then the rest".to_owned(),
        "sk_live_…".to_owned(),
    ]);
}

#[test]
fn a_key_with_other_text_around_it_has_a_warning() {
    let around = [
        format!("Bearer {STRIPE}"),
        format!("key={STRIPE}&page=1"),
        format!("https://{STRIPE}@api.example.com"),
        // The first start has too little behind it, the second one enough.
        format!("not sk_live_ but {STRIPE}"),
    ];
    let rows = around.map(|text| (LR, format!("string text = «\"{text}\"»\n")));
    assert_stripe_keys(&rows);
}

#[test]
fn the_block_of_a_private_key_has_a_warning_and_that_of_a_public_one_has_none() {
    let block = |kind: &str| {
        let text = format!("-----BEGIN {kind}-----\nAAAA\n-----END {kind}-----");
        (
            format!("string text = «\"\"\"\n{text}\n\"\"\"»\n"),
            format!("string text = \"\"\"\n{text}\n\"\"\"\n"),
        )
    };
    let private = ["PRIVATE KEY", "RSA PRIVATE KEY", "OPENSSH PRIVATE KEY"].map(block);
    let public = ["PUBLIC KEY", "CERTIFICATE"].map(block);
    let private = private
        .iter()
        .map(|(marked, _)| (LR, marked.as_str(), vec![looks_like("a private key")]));
    let public = public.iter().map(|(_, plain)| (LR, plain.as_str(), vec![]));
    assert_files(private.chain(public).collect());
}

/// "Every string literal in the project, config file included."
#[test]
fn a_key_has_a_warning_wherever_a_text_may_stand() {
    assert_stripe_keys(&[
        (
            LR,
            format!("function string key() {{ return «\"{STRIPE}\"» }}\n"),
        ),
        // Also where no browser ever gets it: every copy of the repository has it.
        (
            "lib/shop.server.lr",
            format!("string key = «\"{STRIPE}\"»\n"),
        ),
        (
            LR,
            format!("function string key(string of = «\"{STRIPE}\"») {{ return of }}\n"),
        ),
        (
            LR,
            format!("record Shop {{ string key = «\"{STRIPE}\"» }}\n"),
        ),
        (
            LR,
            format!("function string from(string page) {{ return «\"{STRIPE}:@{{page}}\"» }}\n"),
        ),
        (
            LR,
            format!(
                "function List<string> keys() {{ return [\"sk_test_aaaaaaaa\", «\"{STRIPE}\"»] }}\n"
            ),
        ),
        (
            "app.config.lr",
            format!("config {{\n  env {{ @masked string stripeKey = «\"{STRIPE}\"» }}\n}}\n"),
        ),
    ]);
}

/// The warning is on the tag, since an attribute's text has no place of its own.
#[test]
fn a_key_in_an_attribute_has_a_warning_on_its_tag() {
    let pay = |tag: String| {
        let path = "ui/pay.component.lr";
        let file = format!("component Pay(string page) {{\n  {tag}\n  <p>@{{page}}</p>\n}}\n");
        (path, file)
    };
    assert_stripe_keys(&[
        pay(format!("«<div data-key=\"{STRIPE}\"></div>»")),
        pay(format!("«<div data-key=\"{STRIPE}:@{{page}}\"></div>»")),
        pay(format!("<div data-key=@{{«\"{STRIPE}\"»}}></div>")),
        pay("<div data-key=\"pk_live_aaaaaaaa\"></div>".to_owned()),
    ]);
}

/// The text has no key: what fills the hole comes from elsewhere.
#[test]
fn a_text_with_a_hole_for_the_key_has_no_warning() {
    let rows = [
        "function string header(string key) { return \"Bearer @{key}\" }\n",
        "function string key(string rest) { return \"sk_live_@{rest}\" }\n",
    ];
    assert_files(rows.map(|row| (LR, row, vec![])).into());
}

#[test]
fn an_allow_silences_the_warning_in_the_declaration_behind_it() {
    let allow = "@allow(keyInSource, \"an example from the documentation\")";
    assert_stripe_keys(&[
        (LR, format!("{allow}\nstring key = \"{STRIPE}\"\n")),
        (
            LR,
            format!("{allow}\nfunction string key() {{ return \"{STRIPE}\" }}\n"),
        ),
        (
            LR,
            format!(
                "function string key() {{\n  {allow}\n  string shown = \"{STRIPE}\"\n  return shown\n}}\n"
            ),
        ),
        (
            LR,
            format!("record Shop {{\n  {allow} string key = \"{STRIPE}\"\n}}\n"),
        ),
        (
            "ui/pay.component.lr",
            format!(
                "{allow}\ncomponent Pay() {{\n  <input placeholder=\"{STRIPE}\" aria-label=\"Key\">\n}}\n"
            ),
        ),
    ]);
}

#[test]
fn an_allow_silences_no_other_text_and_no_other_lint() {
    let allow = "@allow(keyInSource, \"an example from the documentation\")";
    assert_stripe_keys(&[
        (
            LR,
            format!("{allow}\nstring shown = \"{STRIPE}\"\nstring key = «\"{STRIPE}\"»\n"),
        ),
        (
            LR,
            format!(
                "function string key() {{\n  {allow}\n  string shown = \"{STRIPE}\"\n  string live = «\"{STRIPE}\"»\n  return \"@{{shown}} @{{live}}\"\n}}\n"
            ),
        ),
        (
            LR,
            format!(
                "record Shop {{\n  {allow} string shown = \"{STRIPE}\"\n  string key = «\"{STRIPE}\"»\n}}\n"
            ),
        ),
        (
            LR,
            format!(
                "@allow(suspiciousInputField, \"an example from the documentation\")\nstring key = «\"{STRIPE}\"»\n"
            ),
        ),
    ]);
}

/// "A warning comes behind every error of its line", also behind one that starts further right.
#[test]
fn a_line_with_a_key_and_an_error_shows_the_error() {
    let source = format!(
        "function number length(string key = \"{STRIPE}\") {{ return key }}\nstring shown = \"{STRIPE}\"\n"
    );
    let db = make_db(&[(LR, &source)]);
    let file = db.laros_file(&fp(LR)).expect("a Laros file");
    assert_eq!(
        render_diags(&db, &shown_diagnostics(&db, file)),
        [
            RenderedDiag::expected(T010::TextForNumber {}, LR, &source, "key", 1),
            RenderedDiag::expected(
                L003 {
                    key: "a live Stripe key"
                },
                LR,
                &source,
                &format!("\"{STRIPE}\""),
                1
            ),
        ]
    );
}
