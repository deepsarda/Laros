//! An address with a `(`, a space or a quote in it, like `/img/photo(1).png`: its one error is over all
//! of it, and writes all of it in quotes.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind::{CSS_BAD_URL, CSS_TEXT};

use super::{assert_value, long_url, styled};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

const A_BRACKET: &str = "a `(`";

/// The error of `url`, which starts at byte `start` and holds `what`. Its advice writes `quoted`.
fn bad_url(start: usize, url: &str, what: &str, quoted: &str) -> Diag {
    diag(
        Code::S060,
        start..start + url.len(),
        url,
        &format!("{url} holds {what}, which an address outside quotes can't"),
        &format!("Put the address in quotes: {quoted}."),
    )
}

#[test]
fn an_address_with_brackets_is_one_error_over_all_of_it() {
    for (url, quoted) in [
        ("url(/img/photo(1).png)", "url(\"/img/photo(1).png\")"),
        ("url(a(b))", "url(\"a(b)\")"),
        ("url(a(1)b(2).png)", "url(\"a(1)b(2).png\")"),
        ("url(a((b)c).png)", "url(\"a((b)c).png\")"),
        // The spaces around an address are no part of it.
        ("url( /x(1) )", "url(\"/x(1)\")"),
        ("URL(/photo(1).png)", "URL(\"/photo(1).png\")"),
        // A `\` takes the `(` behind it into the address, in quotes too.
        ("url(/photo\\((1).png)", "url(\"/photo\\((1).png\")"),
    ] {
        assert_value(
            &format!("{url};"),
            &[(CSS_BAD_URL, url), (CSS_TEXT, ";")],
            |start| bad_url(start, url, A_BRACKET, quoted),
        );
    }
}

#[test]
fn an_address_with_brackets_is_one_error_among_other_values() {
    let url = "url(/a(1).png)";
    let whole = (CSS_BAD_URL, url);
    let error = |start| bad_url(start, url, A_BRACKET, "url(\"/a(1).png\")");
    let text = |text| (CSS_TEXT, text);
    assert_value(url, &[whole], error);
    assert_value(
        &format!("{url} no-repeat;"),
        &[whole, text("no-repeat;")],
        error,
    );
    assert_value(
        &format!("none, {url}, none;"),
        &[text("none,"), whole, text(","), text("none;")],
        error,
    );
    assert_value(
        &format!("image-set({url} 1x);"),
        &[text("image-set("), whole, text("1x);")],
        error,
    );
    assert_value(&format!("{url};\n"), &[whole, text(";")], error);
}

/// With one `(` too many, the last `)` is the one that closes the `url(`.
#[test]
fn an_address_that_opens_one_bracket_too_many_ends_before_its_last_one() {
    for (url, first, rest, quoted) in [
        ("url(a(b)", "url(a(b)", ";", "url(\"a(b\")"),
        (
            "url(a(b(c).png)",
            "url(a(b(c)",
            ".png);",
            "url(\"a(b(c).png\")",
        ),
    ] {
        assert_value(
            &format!("{url};"),
            &[(CSS_BAD_URL, first), (CSS_TEXT, rest)],
            |start| bad_url(start, url, A_BRACKET, quoted),
        );
    }
}

/// The address takes the text up to the line's end, or to the `;` of its declaration.
#[test]
fn an_address_with_brackets_left_open_at_its_line_is_closed_by_the_advice() {
    for (after, rest) in [("\n", ".png"), (";\n", ".png;")] {
        let url = "url(/photo(1).png";
        assert_value(
            &format!("{url}{after}"),
            &[(CSS_BAD_URL, "url(/photo(1)"), (CSS_TEXT, rest)],
            |start| bad_url(start, url, A_BRACKET, "url(\"/photo(1).png\")"),
        );
    }
}

#[test]
fn an_address_with_a_space_or_a_quote_is_one_error_over_all_of_it() {
    for (url, what, quoted) in [
        ("url(a b.png)", "a space", "url(\"a b.png\")"),
        ("url( a b.png )", "a space", "url(\"a b.png\")"),
        ("url(a\"b.png)", "a `\"`", "url(\"a\\\"b.png\")"),
        ("url(a'b.png)", "a `'`", "url(\"a'b.png\")"),
    ] {
        assert_value(
            &format!("{url};"),
            &[(CSS_BAD_URL, url), (CSS_TEXT, ";")],
            |start| bad_url(start, url, what, quoted),
        );
    }
}

/// "A right one ends at the first `)` that isn't escaped" (Compiler → 10. The front end → The lexers →
/// Strings, and CSS).
#[test]
fn an_address_with_escaped_brackets_is_right() {
    for url in ["url(/photo\\(1\\).png)", "url(a\\)b.png)", "url(a\\ b.png)"] {
        let input = styled(&format!("p {{ background: {url}; }}"));
        assert_eq!(check(Entry::File, &input).diags, [], "{input}");
    }
}

#[test]
fn a_long_address_with_brackets_is_one_error_over_all_of_it() {
    for more in [300, 5_000] {
        let whole = format!("url(a(b){})", "c".repeat(more));
        // The code to write is cut at 300 characters, as in every advice.
        let written = "c".repeat(300 - "url(\"a(b)".len());
        assert_value(
            &format!("{whole};"),
            &[(CSS_BAD_URL, &whole), (CSS_TEXT, ";")],
            |start| long_url(start, &whole, A_BRACKET, &format!("url(\"a(b){written}…")),
        );
    }
}

/// Where a `)` is missing, the end that was meant is looked for up to 301 characters from the first `)`.
/// Where it's further, the error is over the token alone, and leaves the address out.
#[test]
fn the_end_of_an_address_that_lacks_a_bracket_is_looked_for_in_301_characters() {
    for (more, is_found) in [(298, true), (299, true), (300, false), (5_000, false)] {
        let (first, rest) = ("url(a(b)", "c".repeat(more));
        let whole = format!("{first}{rest}");
        assert_value(
            &format!("{whole};"),
            &[(CSS_BAD_URL, first), (CSS_TEXT, &format!("{rest};"))],
            |start| {
                if !is_found {
                    return bad_url(start, first, A_BRACKET, "url(\"…\")");
                }
                // The code to write is cut at 300 characters, as in every advice.
                let written = "c".repeat(300 - "url(\"a(b)".len());
                long_url(start, &whole, A_BRACKET, &format!("url(\"a(b){written}…"))
            },
        );
    }
}

/// Behind the first `)`, the one that closes the `url(` is looked for past 64 open `(` and no more: a
/// line may hold very many. Behind more, the address ends at its first `)`, as in CSS, and the rest is
/// text of the value. The error is over the whole address where that's near, as where a `)` is missing.
#[test]
fn the_closing_bracket_is_looked_for_past_64_open_ones() {
    let first = "url((a)";
    let after_first = |open: usize| format!("{}b{})", "(".repeat(open), ")".repeat(open));
    for (open, is_one_token, is_near) in [(64, true, true), (65, false, true), (200, false, false)]
    {
        let rest = after_first(open);
        let whole = format!("{first}{rest}");
        let tail = format!("{rest};");
        let tokens = if is_one_token {
            [(CSS_BAD_URL, whole.as_str()), (CSS_TEXT, ";")]
        } else {
            [(CSS_BAD_URL, first), (CSS_TEXT, tail.as_str())]
        };
        assert_value(&format!("{whole};"), &tokens, |start| {
            if is_near {
                let address = &whole["url(".len()..whole.len() - 1];
                long_url(start, &whole, A_BRACKET, &format!("url(\"{address}\")"))
            } else {
                bad_url(start, first, A_BRACKET, "url(\"…\")")
            }
        });
    }
}

/// Outside a `url(…)`, an address "is one error", whose advice puts it in one (Language specification →
/// Lexical structure → Comments, rule 4). Its escapes mean the same between quotes.
#[test]
fn an_address_outside_url_keeps_its_escapes_in_the_advice() {
    let mut wrong = Vec::new();
    let addresses = ["https://a.com/x\\(1\\).png", "https://a.com/a\\ b.png"];
    let text = styled("p { background: §; }");
    for address in addresses {
        let right = format!("url({address})");
        wrong.extend(differs((Entry::File, &text), address, &right, |start| {
            diag(
                Code::S183,
                start..start + address.len(),
                address,
                &format!("`{address}` is a text, and its quotes are missing"),
                &format!("Write url(\"{address}\")."),
            )
        }));
    }
    assert_none(&wrong, addresses.len());
}

#[test]
fn the_tree_of_a_style_block_with_brackets_in_its_addresses() {
    let input = concat!(
        "component C() {\n",
        "  <p>x</p>\n",
        "  style {\n",
        "    .a { background: url(/img/photo(1).png),\n",
        "      url(a(b(c).png); }\n",
        "    .b { background: url(/photo(2).png;\n",
        "    }\n",
        "    .c { background: url( /x(1) ) no-repeat }\n",
        "  }\n",
        "}\n",
    );
    let expected = [
        ("url(/img/photo(1).png)", "url(\"/img/photo(1).png\")"),
        ("url(a(b(c).png)", "url(\"a(b(c).png\")"),
        ("url(/photo(2).png", "url(\"/photo(2).png\")"),
        ("url( /x(1) )", "url(\"/x(1)\")"),
    ]
    .map(|(url, quoted)| bad_url(at(input, url, 0).start, url, A_BRACKET, quoted));
    assert_parse(
        "addresses_with_brackets_in_url",
        Entry::File,
        input,
        &expected,
    );
}
