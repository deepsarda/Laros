//! "The whole address is one error, and its value is the text as it's written" (Language specification
//! → Lexical structure → Comments, rule 4), so no part of `https://example.com/a` is looked up as a
//! name.

use laros_diagnostics::{Arg, messages::S183};

use crate::{assert_errors, error};

#[test]
fn no_part_of_an_address_without_its_quotes_is_a_name() {
    for (source, fix) in [
        ("string home = §\n", Arg::from("\"https://example.com/a\"")),
        (
            "function string f(string s = §) {\n  return s\n}\n",
            Arg::from("\"https://example.com/a\""),
        ),
        (
            "function number f(string s) {\n  return match (s) {\n    § => 1\n    _ => 2\n  }\n}\n",
            Arg::from("\"https://example.com/a\""),
        ),
        (
            "component A() {\n  string url = §\n  <p>@{url}</p>\n}\n",
            Arg::from("\"https://example.com/a\""),
        ),
        (
            "component A() {\n  <a href=@{§}>b</a>\n}\n",
            Arg::from("\"https://example.com/a\""),
        ),
        (
            "component A() {\n  <p>x</p>\n  style {\n    p { background: §; }\n  }\n}\n",
            Arg::from("url(\"https://example.com/a\")"),
        ),
    ] {
        let source = source.replace('§', "«https://example.com/a»");
        println!("{source}");
        assert_errors(
            &[("ui/a.component.lr", &source)],
            &[error(S183 {
                address: "https://example.com/a",
                right: fix,
            })],
        );
    }
}

/// "In the string that the advice writes, a `${id}` in it is a hole", so until then nothing in it is a name,
/// not even one that nothing declares.
#[test]
fn a_name_in_an_address_without_its_quotes_isnt_looked_up() {
    let address = "https://example.com/${nowhere}/a?b=${lost(gone.id)}";
    for source in [
        "string home = §\n",
        "function string f(string s = §) {\n  return s\n}\n",
        "function string f() {\n  return §\n}\n",
        "component A() {\n  <a href=@{§}>b</a>\n}\n",
    ] {
        println!("{source}");
        let expected = error(S183 {
            address,
            right: format!("\"{}\"", address.replace("${", "@{")),
        });
        let source = source.replace('§', &format!("«{address}»"));
        assert_errors(&[("ui/a.component.lr", &source)], &[expected]);
    }
}
