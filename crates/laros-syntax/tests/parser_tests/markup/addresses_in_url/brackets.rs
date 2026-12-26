//! An address with a `(`, a space or a quote in it, like `/img/photo(1).png`: its one error is over all
//! of it, and `laros fix` puts all of it in quotes.

use laros_diagnostics::messages::{S021, S060};
use laros_syntax::SyntaxKind::{CSS_BAD_URL, CSS_TEXT};

use super::assert_value;
use crate::{Diag, Entry, assert_parse, at, diag};

/// Addresses, and what the quick fix writes for each.
const ADDRESSES: [(&str, &str); 8] = [
    ("url(/img/photo(1).png)", "url(\"/img/photo(1).png\")"),
    ("URL(a((b)c).png)", "URL(\"a((b)c).png\")"),
    // The spaces around an address are no part of it.
    ("url( /x(1) )", "url(\"/x(1)\")"),
    // A `\` takes the `(` behind it into the address, in quotes too.
    ("url(/photo\\((1).png)", "url(\"/photo\\((1).png\")"),
    ("url(a b.png)", "url(\"a b.png\")"),
    ("url(a\"b.png)", "url(\"a\\\"b.png\")"),
    ("url(a'b.png)", "url(\"a'b.png\")"),
    // An image written out, with its own spaces, quotes and brackets.
    (
        "url(data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg'><g transform='rotate(45)'/></svg>)",
        "url(\"data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg'><g transform='rotate(45)'/></svg>\")",
    ),
];

/// The error of `url`, which starts at byte `start`. The quick fix writes `quoted`.
fn needs_quotes(start: usize, url: &str, quoted: &str) -> Diag {
    diag(S060 {}, start..start + url.len(), url).safe(quoted)
}

#[test]
fn an_address_that_needs_quotes_is_one_error_over_all_of_it() {
    for (url, quoted) in ADDRESSES {
        let whole = (CSS_BAD_URL, url);
        let text = |text| (CSS_TEXT, text);
        for (value, tokens) in [
            (url.to_owned(), vec![whole]),
            (format!("{url};\n"), vec![whole, text(";")]),
            (
                format!("none, {url} no-repeat;"),
                vec![text("none,"), whole, text("no-repeat;")],
            ),
        ] {
            assert_value(&value, &tokens, |start| needs_quotes(start, url, quoted));
        }
    }
}

#[test]
fn the_tree_of_a_style_block_with_brackets_in_an_address_and_one_left_open() {
    let input = concat!(
        "component C() {\n",
        "  <p>x</p>\n",
        "  style {\n",
        "    .a { background: url(/img/photo(1).png); }\n",
        "    .b { background: url( /x(1) ) no-repeat }\n",
        "    .c { background: url(/open.png;\n",
        "    }\n",
        "  }\n",
        "}\n",
    );
    let error = |url: &str, quoted: &str| needs_quotes(at(input, url, 0).start, url, quoted);
    let open = at(input, "url(/open.png", 0);
    let url = open.start..open.start + "url(".len();
    assert_parse(
        "addresses_with_brackets_in_url",
        Entry::File,
        input,
        &[
            error("url(/img/photo(1).png)", "url(\"/img/photo(1).png\")"),
            error("url( /x(1) )", "url(\"/x(1)\")"),
            diag(S021::AddressInAStyle {}, url, "url(").safe_over(open, "url(/open.png)"),
        ],
    );
}
