//! A value with JavaScript's sign, `${x}`, in a string, in page text and in an attribute's quotes, over whole
//! files. The value is read (Language specification → Lexical structure → Literals → Strings, rule 2), so a
//! name in it that's declared has no error, and every meaning that the message lists compiles.

use laros_diagnostics::messages::S193;

use crate::{Expected, assert_errors, assert_no_errors, error, unknown};

const PATH: &str = "ui/home.component.lr";

/// The error of the sign, wherever it stands.
fn dollar_sign() -> Expected {
    error(S193::DollarSign {}).rewritten_to_do("@{")
}

/// Asserts that the file `wrong` has the `expected` error alone, and each of the `right` ones has none.
#[track_caller]
fn assert_meanings(wrong: &str, expected: Expected, right: &[String]) {
    println!("{wrong}");
    assert_errors(&[(PATH, wrong)], &[expected]);
    for program in right {
        println!("{program}");
        assert_no_errors(&[(PATH, program)]);
    }
}

#[test]
fn a_value_with_the_wrong_sign_in_an_attribute_is_the_one_error_of_its_file() {
    let link = |text: &str| {
        format!("component Home(string slug) {{\n  <a href={text} class=\"b\">Read it</a>\n}}\n")
    };
    assert_meanings(
        &link("\"/blog/«${»slug}\""),
        dollar_sign(),
        &[
            link("\"/blog/@{slug}\""),
            link("\"/blog/$@{slug}\""),
            link("\"/blog/$\\{slug\\}\""),
        ],
    );
    assert_meanings(
        &link("\"/\\«${»slug}\""),
        error(S193::BehindABackslash {}),
        &[link("\"/$\\{slug\\}\""), link("\"/\\\\@{slug}\"")],
    );
}

#[test]
fn a_value_with_the_wrong_sign_in_a_string_is_the_one_error_of_its_file() {
    let greeting = |text: &str| {
        format!("component Home(string name) {{\n  string hi = {text}\n  <p>@{{hi}}</p>\n}}\n")
    };
    assert_meanings(
        &greeting("\"Hello «${»name}\""),
        dollar_sign(),
        &[
            greeting("\"Hello @{name}\""),
            greeting("\"Hello $@{name}\""),
            greeting("\"Hello $\\{name\\}\""),
        ],
    );
    assert_meanings(
        &greeting("\"\"\"\n    Hello\n    «${»name}\n    \"\"\""),
        dollar_sign(),
        &[
            greeting("\"\"\"\n    Hello\n    @{name}\n    \"\"\""),
            greeting("\"\"\"\n    Hello\n    $\\{name\\}\n    \"\"\""),
        ],
    );
}

#[test]
fn a_value_with_the_wrong_sign_on_a_page_is_the_one_error_of_its_file() {
    let page =
        |text: &str| format!("component Home(string price) {{\n  <p>It costs {text} now</p>\n}}\n");
    assert_meanings(
        &page("«${»price}"),
        dollar_sign(),
        &[page("@{price}"), page("$@{price}"), page("$\\{price\\}")],
    );
}

/// The name in the value is looked up as with the right sign, so a wrong one has its own error.
#[test]
fn an_unknown_name_behind_the_wrong_sign_is_an_error_too() {
    let file = "component Home() {\n  <p>Hello «${»\n    «nope»}</p>\n}\n";
    assert_errors(&[(PATH, file)], &[dollar_sign(), unknown("nope", None)]);
}
