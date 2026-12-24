//! "A `var(…)` in it is an error of its own, because CSS reads none there: the property has to hold the
//! whole `url("…")`." Quotes around the address would change nothing.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;
use laros_syntax::SyntaxKind::{CSS_BAD_URL, CSS_TEXT, CSS_UNCLOSED_URL};

use super::assert_value;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error of `url`, which starts at byte `start` and reads `property`.
fn reads(start: usize, url: &str, property: &str) -> Diag {
    diag(
        Code::S185,
        start..start + url.len(),
        url,
        &format!("{url} doesn't read `{property}`: a url(…) takes its address as it's written"),
        &format!(
            "Put the whole `url(\"…\")` in the property, `{property}: url(\"…\")`, and write `var({property})` here."
        ),
    )
}

/// Asserts that `value` is one error, over its `url`, and is read as `tokens`.
#[track_caller]
fn assert_reads(value: &str, url: &str, property: &str, tokens: &[(SyntaxKind, &str)]) {
    assert_value(value, tokens, |start| reads(start, url, property));
}

#[test]
fn a_property_read_in_url_is_one_error_that_says_where_the_url_goes() {
    for (url, property, first, rest) in [
        ("url(var(--hero))", "--hero", "url(var(--hero)", ");"),
        (
            "url(VAR( --hero, /a.png))",
            "--hero",
            "url(VAR( --hero, /a.png)",
            ");",
        ),
        (
            "url(/img/var(--name).png)",
            "--name",
            "url(/img/var(--name)",
            ".png);",
        ),
        ("url( var(--a_b-1) )", "--a_b-1", "url( var(--a_b-1)", ");"),
        ("URL(var(--Hero))", "--Hero", "URL(var(--Hero)", ");"),
    ] {
        let tokens = [(CSS_BAD_URL, first), (CSS_TEXT, rest)];
        assert_reads(&format!("{url};"), url, property, &tokens);
    }
}

/// That it isn't closed is no second error, and no other one either: closed, it would still read
/// nothing.
#[test]
fn a_property_read_in_a_url_left_open_at_its_line_is_the_same_error() {
    // One `)` is missing, and the token ends at the other.
    for (url, property, first, rest) in [
        ("url(var(--hero)", "--hero", "url(var(--hero)", ""),
        (
            "url(/img/var(--name).png",
            "--name",
            "url(/img/var(--name)",
            ".png",
        ),
    ] {
        for end in ["", ";"] {
            let rest = format!("{rest}{end}");
            let tokens = [(CSS_BAD_URL, first), (CSS_TEXT, rest.as_str())];
            let tokens = &tokens[..if rest.is_empty() { 1 } else { 2 }];
            assert_reads(&format!("{url}{end}\n"), url, property, tokens);
        }
    }
    // Both are missing, and the token ends at its line.
    for (url, property) in [
        ("url(var(--hero", "--hero"),
        ("url(var(--hero;", "--hero"),
        ("url(/img/var(--name", "--name"),
    ] {
        let tokens = [(CSS_UNCLOSED_URL, url)];
        assert_reads(&format!("{url}\n"), url, property, &tokens);
    }
}

/// None of these reads a property, so quotes are all that the address lacks.
#[test]
fn a_bracket_that_reads_no_property_only_needs_quotes() {
    for (address, first) in [
        ("my-var(--x)", "url(my-var(--x)"),
        ("var(1)", "url(var(1)"),
        ("var(--)", "url(var(--)"),
        ("var(-x)", "url(var(-x)"),
        ("var (--x)", "url(var (--x)"),
    ] {
        let url = format!("url({address})");
        let tokens = [(CSS_BAD_URL, first), (CSS_TEXT, ");")];
        assert_value(&format!("{url};"), &tokens, |start| {
            diag(
                Code::S060,
                start..start + url.len(),
                &url,
                &format!("{url} holds a `(`, which an address outside quotes can't"),
                &format!("Put the address in quotes: url(\"{address}\")."),
            )
        });
    }
}

#[test]
fn the_tree_of_a_style_block_that_reads_properties_in_url() {
    let input = concat!(
        "component C() {\n",
        "  <p>x</p>\n",
        "  style {\n",
        "    .a { background: url(var(--hero)) no-repeat; }\n",
        "    .b { background: url(/img/var(--name).png;\n",
        "    }\n",
        "    .c { background: url(var(--last;\n",
        "    }\n",
        "  }\n",
        "}\n",
    );
    let expected = [
        ("url(var(--hero))", "--hero"),
        ("url(/img/var(--name).png", "--name"),
        ("url(var(--last;", "--last"),
    ]
    .map(|(url, property)| reads(at(input, url, 0).start, url, property));
    assert_parse("properties_read_in_url", Entry::File, input, &expected);
}
