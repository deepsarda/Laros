//! "A `var(…)` in it is an error of its own, because CSS reads none there: the property has to hold the
//! whole `url("…")`." Quotes around the address would change nothing, so there's no quick fix.

use laros_diagnostics::messages::S185;
use laros_syntax::SyntaxKind::{CSS_BAD_URL, CSS_TEXT};

use super::assert_value;
use crate::diag;

#[test]
fn a_property_read_in_url_is_one_error_that_says_where_the_url_goes() {
    for url in [
        "url(var(--hero))",
        "url( var(--hero, /a.png) )",
        "url(/img/var(--name).png)",
    ] {
        let tokens = [(CSS_BAD_URL, url), (CSS_TEXT, ";")];
        assert_value(&format!("{url};"), &tokens, |start| {
            diag(S185 {}, start..start + url.len(), url)
        });
    }
}
