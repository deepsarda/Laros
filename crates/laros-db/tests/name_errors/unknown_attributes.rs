//! The name behind an attribute's `@` is one of those that Laros has (Language specification → Attributes →
//! Syntax, rule 3). `doc_examples` compares the compiler's names with the specification's tables.

use laros_diagnostics::messages::S206;

use crate::{Expected, assert_errors, error};

fn near(name: &str, near: &str) -> Expected {
    error(S206::Near { name, near }).rewritten_to_do(near)
}

fn unknown(name: &str) -> Expected {
    error(S206::Unknown { name })
}

#[test]
fn a_misspelled_attribute_is_offered_the_nearest_one_wherever_it_stands() {
    for (path, code, expected) in [
        (
            "lib/a.server.lr",
            "@«pubic»\nexpose function string a() { return \"x\" }\n",
            near("pubic", "public"),
        ),
        (
            "lib/a.server.lr",
            "@public @«ratelimit»(5 per 1m, by: Ip)\nexpose function string a() { return \"x\" }\n",
            near("ratelimit", "rateLimit"),
        ),
        (
            "lib/a.lr",
            "record SignUp {\n  @«lenght»(min: 1) string name\n}\n",
            near("lenght", "length"),
        ),
        (
            "lib/a.lr",
            "@«Email» newtype Email(string)\n",
            near("Email", "email"),
        ),
        (
            "routes/page.lr",
            "@«share»\npage Home() { <p>a</p> }\n",
            near("share", "shared"),
        ),
    ] {
        println!("{code}");
        assert_errors(&[(path, code)], &[expected]);
    }
}

#[test]
fn an_attribute_that_is_like_none_has_no_quick_fix() {
    for name in ["Authorize", "Injectable", "cached"] {
        println!("{name}");
        let file = format!("@«{name}»\nexpose function string a() {{ return \"x\" }}\n");
        assert_errors(&[("lib/a.server.lr", &file)], &[unknown(name)]);
    }
}
