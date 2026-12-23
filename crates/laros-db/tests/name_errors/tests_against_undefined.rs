//! `x is undefined` compares a value with one, and "to compare with a whole value, use `==`"
//! (Language specification → Expressions → is, rule 1). `undefined` and `nil` are Laros's `null`
//! (API reference → 3.10 JavaScript globals and what replaces them), so the advice is the whole
//! comparison, and not `null` alone, which can't stand after `is`.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error};

const PATH: &str = "lib/a.lr";

fn compare(name: &str, tested: &str) -> Expected {
    error(
        Code::F008,
        &format!("Laros has no `{name}`"),
        &format!("Use `{tested} == null`."),
    )
}

/// Each in every place a test stands, with what it tests written as the program has it. There's no
/// edit: `laros fix` would have to change the `is` too.
#[test]
fn a_test_with_is_against_undefined_or_nil_is_told_to_compare_with_null() {
    for name in ["undefined", "nil"] {
        // In brackets, `x ?? 1 == null` would compare the `1`.
        for tested in ["x", "p.nick", "l[0]", "first(l)", "(x ?? 1)"] {
            for place in [
                "if (¤) { return }",
                "if (!(¤)) { return }",
                "while (¤ && x == 1) { return }",
                "boolean b = x == 1 || ¤",
                "log.info(¤)",
            ] {
                let test = format!("{tested} is «{name}»");
                println!("{}", place.replace('¤', &test));
                let file = format!(
                    "record P {{ string? nick }}\nfunction number? first(List<number?> l) {{ return l[0] }}\nfunction void go(number? x, P p, List<number?> l) {{\n  {}\n}}\n",
                    place.replace('¤', &test)
                );
                assert_errors(&[(PATH, &file)], &[compare(name, tested)]);
            }
        }
    }
}

#[test]
fn a_test_against_undefined_in_markup_is_told_to_compare_with_null() {
    let path = "components/c.component.lr";
    for name in ["undefined", "nil"] {
        let file = format!(
            "component C(string? title) {{\n  <div>\n    @if (title is «{name}») {{ <p>None</p> }}\n    <p hidden=@{{title is «{name}»}}>a</p>\n  </div>\n}}\n"
        );
        assert_errors(
            &[(path, &file)],
            &[compare(name, "title"), compare(name, "title")],
        );
    }
}

/// As everywhere, a name that the file declares is its own: here a type to test for.
#[test]
fn a_type_of_the_files_own_may_be_tested_for() {
    assert_no_errors(&[(
        PATH,
        "record Undefined { string s }\nunion U = type Undefined | type Nil\nrecord Nil { string s }\nfunction void go(U x) { log.info(x is Undefined, x is Nil) }\n",
    )]);
}
