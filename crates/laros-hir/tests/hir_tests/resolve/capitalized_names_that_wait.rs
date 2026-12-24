//! `CaseWaiting` is for "a capitalized name that is no type in scope, where a case can stand". Where
//! none can, "an unknown name is an error at once" (Compiler → 10. The front end → Name resolution,
//! the row `CaseWaiting`), so there a name is found or it's `Unknown`.

use crate::resolve::whole_file::resolve_whole_file;

/// The names of `statement` in a function below a union, each as `name = what it resolves to`, and
/// the texts its errors are at.
fn names_of(statement: &str) -> (Vec<String>, Vec<String>) {
    let src = format!(
        "union Shape = Circle(number r) | Square\nfunction void f<T>(number n) {{\n  {statement}\n}}\n"
    );
    let file = resolve_whole_file("lib/a.lr", &src);
    let names = file.names.iter().filter_map(|name| {
        let (place, rest) = name.split_once(' ').expect("a place and a name");
        place.starts_with("3:").then(|| String::from(rest))
    });
    let errors = file.errors.into_iter().map(|e| {
        assert!(e.at.starts_with("3:"), "{}: {}", e.at, e.message);
        e.text
    });
    (names.collect(), errors.collect())
}

#[test]
fn a_capitalized_name_waits_only_where_a_case_can_stand() {
    for (statement, names, errors) in [
        (
            "g(Circl(1))",
            vec!["g = unknown", "Circl = a case, by the value's type"],
            vec!["g"],
        ),
        (
            "g([Pending])",
            vec!["g = unknown", "Pending = a case, by the value's type"],
            vec!["g"],
        ),
        (
            "Shape s = Squar",
            vec!["Shape = union Shape", "Squar = a case, by the value's type"],
            vec![],
        ),
        (
            "boolean b = n is Sq",
            vec![
                "boolean = std boolean",
                "n = local 2:27",
                "Sq = a case, by the value's type",
            ],
            vec![],
        ),
        ("Shpe.go()", vec!["Shpe = unknown"], vec!["Shpe"]),
        ("Shpe?.go()", vec!["Shpe = unknown"], vec!["Shpe"]),
        ("Shpe\"a\"", vec!["Shpe = unknown"], vec!["Shpe"]),
        ("Shpe = 1", vec!["Shpe = unknown"], vec!["Shpe"]),
        ("Shpe.x = 1", vec!["Shpe = unknown"], vec!["Shpe"]),
        ("Shape.go()", vec!["Shape = union Shape"], vec![]),
        ("T.go()", vec!["T = type parameter T"], vec![]),
    ] {
        let expected: Vec<String> = names.into_iter().map(String::from).collect();
        assert_eq!(
            names_of(statement),
            (expected, errors.into_iter().map(String::from).collect()),
            "{statement}"
        );
    }
}
