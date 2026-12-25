//! A hole whose `}` is forgotten "ends before the quote of the text around it" (Language specification →
//! Lexical structure → Literals → Strings, rule 5), and what it holds is read. So its names are used and
//! known as with the hole closed, one that's declared nowhere is reported, and what follows the quote is
//! no code whose words would be names declared nowhere.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error, unknown};

/// The error of a hole's `opener`, which no `}` closes.
fn left_open(opener: &str) -> Expected {
    error(
        Code::S021,
        &format!("this `{opener}` is never closed"),
        "Close it with `}` where its code ends.",
    )
}

#[test]
fn the_text_after_a_quoted_value_with_a_hole_left_open_names_nothing() {
    for value in ["a «@{»b", "«@{»b", "«@{»f(b)", "/«@{»b.length"] {
        for after in [
            ">Hi there</p>",
            " id=\"some words\">Hi there</p>",
            " title=@{b}>Hi @{b} there</p>",
        ] {
            let file = format!(
                "function string f(string b) {{ return b }}\ncomponent C(string b) {{\n  <p class=\"{value}\"{after}\n  <b>more words</b>\n}}\n"
            );
            println!("{file}");
            assert_errors(&[("components/c.component.lr", &file)], &[left_open("@{")]);
        }
    }
}

#[test]
fn the_code_after_a_string_with_a_hole_left_open_names_nothing_new() {
    for statement in [
        "string s = \"hi «${»b\"",
        "string s = \"hi «${»b\" + b",
        "log.info(\"hi «${»b\", b)",
        "List<string> s = [\"hi «${»b.length\", \"some words\"]",
        "string s = \"hi ${b} and «${»b\"",
        "string s = \"a ${f(\"some ${b} and «${»b\")} words\"",
        "if (b == \"hi «${»b\") { log.info(\"some words\") }",
        "return match (b) { \"some words\" => \"hi «${»b\"; _ => \"more words\" }",
    ] {
        let file = format!(
            "function string f(string b) {{\n  {statement}\n  log.info(\"more words\")\n  return b\n}}\n"
        );
        println!("{file}");
        assert_errors(&[("lib/a.lr", &file)], &[left_open("${")]);
    }
}

#[test]
fn a_name_declared_nowhere_in_a_hole_left_open_is_reported() {
    assert_errors(
        &[(
            "components/c.component.lr",
            "component C(string b) {\n  <p class=\"a «@{»«qqqq»\" id=\"@{b}\">Hi</p>\n}\n",
        )],
        &[left_open("@{"), unknown("qqqq", None)],
    );
    assert_errors(
        &[(
            "lib/a.lr",
            "function string f(string b) {\n  return \"hi «${»«qqqq»\" + b\n}\n",
        )],
        &[left_open("${"), unknown("qqqq", None)],
    );
}

/// The same places with nothing forgotten, a hole closed right before the quote among them, have no error
/// at all: each name is known where it's used, and no word of a text is taken for one.
#[test]
fn correct_values_and_strings_with_holes_have_no_error() {
    for value in [
        "a @{b}",
        "@{b}",
        "@{f(b)}",
        "@{f(\"some words\")}",
        "/@{b.length}",
        "@{b}@{b}",
        "a@words.com",
        "$5 {0} \\{words\\}",
    ] {
        for after in [
            ">Hi there</p>",
            " id=\"some words\">Hi there</p>",
            " title=@{b}>say \"Hi\" @{b}\" there</p>",
        ] {
            let file = format!(
                "function string f(string b) {{ return b }}\ncomponent C(string b) {{\n  <p class=\"{value}\"{after}\n  <b>more words</b>\n}}\n"
            );
            println!("{file}");
            assert_no_errors(&[("components/c.component.lr", &file)]);
        }
    }
    for statement in [
        "string s = \"hi ${b}\"",
        "string s = \"hi \\${words}\"",
        "string s = \"hi $words {words} @{words}\"",
        "log.info(\"hi ${b}\")",
        "List<string> s = [\"hi ${b.length}\", \"some words\"]",
        "string s = \"a ${f(\"some ${b}\")} words\"",
        "if (b == \"hi ${b}\") { log.info(\"some words\") }",
        "return match (b) { \"some words\" => \"hi ${b}\"; _ => \"more words\" }",
    ] {
        let file = format!(
            "function string f(string b) {{\n  {statement}\n  log.info(\"more words\")\n  return b\n}}\n"
        );
        println!("{file}");
        assert_no_errors(&[("lib/a.lr", &file)]);
    }
}
