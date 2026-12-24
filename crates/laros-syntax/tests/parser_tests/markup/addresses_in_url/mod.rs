//! An address without its quotes in the `url(…)` of a `style` block: "a space, a quote or a `(` is
//! invalid CSS (rule 5): an address with one goes in quotes. The whole address is that one error, up to
//! the `)` that closes the `url(` on its line, though CSS ends it at the first `)`: nothing in it is
//! read as CSS. Where no `)` on the line closes the `url(`, it ends at the first one" (Language
//! specification → Styles → Syntax, rule 7).

mod brackets;
mod correct_addresses;
mod data_images;
mod properties;

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;
use laros_syntax::SyntaxKind::{CSS_L_BRACE, CSS_R_BRACE, CSS_TEXT};

use crate::around::around;
use crate::{Diag, Entry, at, check, diag};

/// A file whose `style` block holds `rule`, with another rule and a declaration below it.
fn styled(rule: &str) -> String {
    format!(
        "component C() {{\n  <p>x</p>\n  style {{\n    {rule}\n    b {{ color: red; }}\n  }}\n}}\nrecord Below {{ string s }}\n"
    )
}

/// The rule that gives `value` to a property. A `value` that ends with a line break has the rule's `}`
/// on the next line.
fn rule_of(value: &str) -> String {
    let before_brace = if value.ends_with('\n') { "    " } else { " " };
    format!("p {{ background: {value}{before_brace}}}")
}

/// Asserts that the rule with `value` has one error, which `expected` gives for the place where
/// `value`'s first `url(` starts, that its value is read as `tokens`, and that the tree around the rule
/// is the one around a rule that's right.
#[track_caller]
fn assert_value(value: &str, tokens: &[(SyntaxKind, &str)], expected: impl FnOnce(usize) -> Diag) {
    let rule = rule_of(value);
    let input = styled(&rule);
    let place = at(&input, &rule, 0);
    let url = place.start + rule.to_lowercase().find("url(").expect("an address");
    let checked = check(Entry::File, &input);
    assert_eq!(checked.diags, [expected(url)], "{input}");

    let found: Vec<(SyntaxKind, String)> = checked
        .root()
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| !token.kind().is_trivia())
        .filter(|token| place.contains(&usize::from(token.text_range().start())))
        .map(|token| (token.kind(), token.text().to_owned()))
        .collect();
    let before = [
        (CSS_TEXT, "p"),
        (CSS_L_BRACE, "{"),
        (CSS_TEXT, "background:"),
    ];
    let whole: Vec<(SyntaxKind, String)> = before
        .iter()
        .chain(tokens)
        .chain(&[(CSS_R_BRACE, "}")])
        .map(|&(kind, text)| (kind, text.to_owned()))
        .collect();
    assert_eq!(found, whole, "{input}");

    let right = rule_of("none;");
    let meant = check(Entry::File, &styled(&right));
    assert_eq!(meant.diags, []);
    assert_eq!(
        around(&checked.root(), &place),
        around(&meant.root(), &(place.start..place.start + right.len())),
        "{input}"
    );
}

/// The error of `whole`, an address that holds `what` and is longer than a message shows. Its advice
/// writes `quoted`.
fn long_url(start: usize, whole: &str, what: &str, quoted: &str) -> Diag {
    diag(
        Code::S060,
        start..start + whole.len(),
        whole,
        &format!(
            "{}… holds {what}, which an address outside quotes can't",
            &whole[..100]
        ),
        &format!("Put the address in quotes: {quoted}."),
    )
}
