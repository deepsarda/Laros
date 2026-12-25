//! "The whole address is one error, and its value is the text as it's written" (Language specification
//! → Lexical structure → Comments, rule 4), so no part of `https://example.com/a` is looked up as a
//! name.

use laros_diagnostics::Code;

use crate::{assert_errors, error};

#[test]
fn no_part_of_an_address_without_its_quotes_is_a_name() {
    let message = "`https://example.com/a` is a text, and its quotes are missing";
    for (source, fix) in [
        ("string home = §\n", "Write \"https://example.com/a\"."),
        (
            "function string f(string s = §) {\n  return s\n}\n",
            "Write \"https://example.com/a\".",
        ),
        (
            "function number f(string s) {\n  return match (s) {\n    § => 1\n    _ => 2\n  }\n}\n",
            "Write \"https://example.com/a\".",
        ),
        (
            "component A() {\n  string url = §\n  <p>@{url}</p>\n}\n",
            "Write \"https://example.com/a\".",
        ),
        (
            "component A() {\n  <a href=@{§}>b</a>\n}\n",
            "Write \"https://example.com/a\".",
        ),
        (
            "component A() {\n  <p>x</p>\n  style {\n    p { background: §; }\n  }\n}\n",
            "Write url(\"https://example.com/a\").",
        ),
    ] {
        let source = source.replace('§', "«https://example.com/a»");
        println!("{source}");
        assert_errors(
            &[("ui/a.component.lr", &source)],
            &[error(Code::S183, message, fix)],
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
        let expected = error(
            Code::S183,
            &format!("`{address}` is a text, and its quotes are missing"),
            &format!("Write \"{}\".", address.replace("${", "@{")),
        );
        let source = source.replace('§', &format!("«{address}»"));
        assert_errors(&[("ui/a.component.lr", &source)], &[expected]);
    }
}
