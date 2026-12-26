//! "The whole address is one error, and its value is the text as it's written" (Language specification
//! → Lexical structure → Comments, rule 4), so no part of `https://example.com/a` is looked up as a
//! name.

use laros_diagnostics::messages::S183;

use crate::{assert_errors, error};

/// Not even a name in a `${…}`, which is a hole only in the string that the quick fix writes.
#[test]
fn no_part_of_an_address_without_its_quotes_is_a_name() {
    let address = "https://example.com/${nowhere}/a?b=${lost(gone.id)}";
    let quoted = "\"https://example.com/@{nowhere}/a?b=@{lost(gone.id)}\"";
    for (source, address, right) in [
        ("string home = §\n", address, quoted),
        (
            "function string f(string s = §) {\n  return s\n}\n",
            address,
            quoted,
        ),
        (
            "component A() {\n  <a href=@{§}>b</a>\n}\n",
            address,
            quoted,
        ),
        (
            "component A() {\n  <p>x</p>\n  style {\n    p { background: §; }\n  }\n}\n",
            "https://example.com/a",
            "url(\"https://example.com/a\")",
        ),
    ] {
        let source = source.replace('§', &format!("«{address}»"));
        println!("{source}");
        let expected = error(S183::Address {}).rewritten_as(right);
        assert_errors(&[("ui/a.component.lr", &source)], &[expected]);
    }
}
