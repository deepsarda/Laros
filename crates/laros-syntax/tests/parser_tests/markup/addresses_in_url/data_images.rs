//! An image written out in an unquoted `url(…)`, whose own text has spaces, quotes and brackets. "The
//! whole address is that one error, up to the `)` that closes the `url(` on its line, though CSS ends it
//! at the first `)`: nothing in it is read as CSS" (Language specification → Styles → Syntax, rule 7).

use laros_diagnostics::NoteId;
use laros_syntax::SyntaxKind::{CSS_BAD_URL, CSS_TEXT};

use super::{assert_value, long_url};

#[test]
fn an_image_written_out_in_url_is_one_error_and_the_rules_after_it_read_as_usual() {
    for svg in [
        "<svg xmlns='http://www.w3.org/2000/svg'><path transform='rotate(45)' d='M0 0h8v8z'/></svg>",
        // Its `;`, `{` and `}` end neither the declaration nor the rule.
        "<svg xmlns='http://www.w3.org/2000/svg'><g style='fill:red;a{b:c}' transform='rotate(45)'/></svg>",
        "<svg xmlns='http://www.w3.org/2000/svg'><g transform='rotate(45) scale(2)'><g filter='url(#f)'/></g></svg>",
    ] {
        let address = format!("data:image/svg+xml,{svg}");
        let url = format!("url({address})");
        for (after, tokens) in [
            (";", &[(CSS_TEXT, ";")][..]),
            (" no-repeat;", &[(CSS_TEXT, "no-repeat;")]),
        ] {
            let tokens = [&[(CSS_BAD_URL, url.as_str())], tokens].concat();
            assert_value(&format!("{url}{after}"), &tokens, |start| {
                long_url(start, &url, NoteId::ASpace, &format!("url(\"{address}\")"))
            });
        }
    }
}
