//! Correct addresses that look most like one that has to go in quotes, or like a property read in one:
//! they have no error. In quotes an address may hold a space, a quote or a `(`, outside them it may with a
//! `\` before each, and `var(…)` is read anywhere but in a `url(…)` (Language specification → Styles →
//! Syntax, rule 7).

use super::styled;
use crate::around::assert_none;
use crate::{Entry, assert_parse, check};

const CORRECT: [&str; 28] = [
    "url(a.png)",
    "url( /a.png )",
    "url(/a-b_c.png?x=1&y=2#z)",
    "url(https://a.com/b,c;v=1/d.png)",
    "url(data:image/png;base64,iVBORw0KGgo=)",
    "url(#gradient)",
    "url()",
    "URL(a.png)",
    "url(/photo\\(1\\).png)",
    "url(a\\ b.png)",
    "url(a\\)b.png)",
    "url(a\\'b.png)",
    "url(\"/photo(1).png\")",
    "url( \"a b.png\" )",
    "url('a b.png')",
    "url(\n      \"/b.woff2\"\n    ) format(\"woff2\")",
    "url(\r\n      '/a.png')",
    "url(\"a'b.png\")",
    "url(\"data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg'><g style='a{b:c}' transform='rotate(45)'/></svg>\")",
    "url(a.png) no-repeat, url(\"b(1).png\")",
    "image-set(url(a.png) 1x, url(\"b c.png\") 2x)",
    "linear-gradient(rgba(0, 0, 0, 0.5), red), url(a.png)",
    "var(--hero)",
    "var(--hero, url(a.png))",
    "url(a.png) var(--x)",
    "url(var-hero.png)",
    "url(\"var(--hero)\")",
    "\"url(a b.png)\"",
];

#[test]
fn a_correct_address_has_no_error() {
    let mut wrong = Vec::new();
    for value in CORRECT {
        for end in [";", " !important;", "", ";\n"] {
            let input = styled(&format!("p {{ background: {value}{end} }}"));
            let found = check(Entry::File, &input).diags;
            if !found.is_empty() {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, CORRECT.len() * 4);
}

#[test]
fn the_tokens_of_correct_addresses() {
    let rules = concat!(
        "p { background: url(/photo\\(1\\).png) no-repeat, url( a.png ); }\n",
        "    i { background: url(\"a (1).png\"), var(--hero, url(b.png)); }",
    );
    assert_parse("correct_addresses_in_url", Entry::File, &styled(rules), &[]);
}
