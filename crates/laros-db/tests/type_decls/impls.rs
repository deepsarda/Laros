//! An `impl` of an interface has the interface's functions, with the same types, and nothing else (Language
//! specification → Types → Where an impl block goes, rule 3).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T009;

use super::*;

const DECLARED: &str = "\
interface Named { function string title(number most) }
interface Scaled { function Self scaled(number by) }
record Version { number major }
";

fn errors_of(row: &str) -> (String, Vec<RenderedDiag>) {
    let source = format!("{DECLARED}{row}\n");
    let db = make_db(&[("lib/a.lr", &source)]);
    let errors = file_diags_rendered(&db, "lib/a.lr");
    (source, errors)
}

#[test]
fn an_impl_may_have_names_and_defaults_of_its_own() {
    for row in [
        "impl Named for Version { function string title(number most) { return \"v\" } }",
        "impl Named for Version { function string title(number length) { return \"v\" } }",
        "impl Named for Version { function string title(number most = 8) { return \"v\" } }",
        "impl Scaled for Version { function Version scaled(number by) { return self } }",
        "impl Comparable for Version { function number compare(Version other) { return self.major - other.major } }",
    ] {
        assert_eq!(errors_of(row).1, vec![], "{row}");
    }
}

#[test]
fn an_impl_with_other_types_or_another_function_is_an_error_at_that_function() {
    let other =
        |interface: &'static str, method: &'static str, expected: &'static str| -> Message {
            T009::OtherSignature {
                interface,
                method,
                expected,
            }
            .into()
        };
    let title = || other("Named", "title", "function string title(number most)");
    let compare = || {
        other(
            "Comparable",
            "compare",
            "function number compare(Version other)",
        )
    };
    let rows = [
        (
            "impl Named for Version { function number title(number most) { return 1 } }",
            "title",
            title(),
        ),
        (
            "impl Named for Version { function void title(number most) {} }",
            "title",
            title(),
        ),
        (
            "impl Named for Version { function string title() { return \"v\" } }",
            "title",
            title(),
        ),
        (
            "impl Named for Version { function string title(string most) { return most } }",
            "title",
            title(),
        ),
        (
            "impl Named for Version { function string title(number most, number least) { return \"v\" } }",
            "title",
            title(),
        ),
        (
            "impl Comparable for Version { function boolean compare(Version other) { return true } }",
            "compare",
            compare(),
        ),
        (
            "impl Comparable for Version { function number compare(number other) { return other } }",
            "compare",
            compare(),
        ),
        // `Self` is written as the type that the `impl` is for.
        (
            "impl Scaled for Version { function number scaled(number by) { return by } }",
            "scaled",
            other("Scaled", "scaled", "function Version scaled(number by)"),
        ),
        (
            "impl Named for Version { function string title(number most) { return \"v\" }\n  function string shout() { return \"V\" } }",
            "shout",
            T009::NotInInterface {
                interface: "Named",
                r#type: "Version",
                method: "shout",
            }
            .into(),
        ),
    ];
    let mut wrong = Vec::new();
    for (row, function, message) in rows {
        let (source, found) = errors_of(row);
        // The interface has the name first, above the `impl`.
        let in_the_impl = source[..source.find("impl ").expect("an `impl`")]
            .matches(function)
            .count();
        let expected = vec![RenderedDiag::expected(
            message,
            "lib/a.lr",
            &source,
            function,
            in_the_impl,
        )];
        if found != expected {
            wrong.push(format!(
                "{row}\n  expected {expected:#?}\n  found {found:#?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}
