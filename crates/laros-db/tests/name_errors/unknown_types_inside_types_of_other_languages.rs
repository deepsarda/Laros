//! "A type's name from another language gets Laros's own name for it", and what it holds is a type as
//! ever: one that's declared nowhere is still "no type named", with an error of its own at its place,
//! since the advice writes it again. "A type of yours with such a name is found first, as ever"
//! (Language specification → Declarations → Scope).

use laros_diagnostics::Code;

use crate::types_of_other_languages::write_instead;
use crate::{Expected, assert_errors, assert_no_errors, error, no_foreign_type, no_type};

const PATH: &str = "lib/a.lr";

const NONE_OF_REACT: &str = "Laros has none of React's types, so write the type it holds.";

/// `F034` for the type `name`, with `advice` for what to write.
fn no_such_type(name: &str, advice: &str) -> Expected {
    error(
        Code::F034,
        &format!("no type named {name} is declared or imported"),
        advice,
    )
}

fn no_promise() -> Expected {
    no_foreign_type("Promise")
}

/// `S152`, for a type written as TypeScript does.
fn as_in_typescript(written: &str, laros: &str) -> Expected {
    error(
        Code::S152,
        &format!("`{written}` is how TypeScript writes this type"),
        &format!("Write `{laros}`."),
    )
}

/// A type of another language's around `§`, and the error it has with any type there: at the whole type, or at
/// what's marked.
fn around(name: &str) -> Vec<(&'static str, Expected)> {
    vec![
        ("Array<§>", write_instead("Array", &format!("List<{name}>"))),
        ("Vec<§>", write_instead("Vec", &format!("List<{name}>"))),
        (
            "HashSet<§>",
            write_instead("HashSet", &format!("Set<{name}>")),
        ),
        (
            "HashMap<§, int>",
            write_instead("HashMap", &format!("Map<{name}, number>")),
        ),
        (
            "Record<string, §>",
            write_instead("Record", &format!("Map<string, {name}>")),
        ),
        ("Readonly<§>", write_instead("Readonly", name)),
        ("Readonly<§, Vec<int>>", write_instead("Readonly", name)),
        (
            "Vec<Readonly<§>>",
            write_instead("Vec", &format!("List<{name}>")),
        ),
        ("«Promise»<§>", no_promise()),
        ("React.FC<§>", no_such_type("React.FC", NONE_OF_REACT)),
        ("FC<§>", no_such_type("FC", NONE_OF_REACT)),
    ]
}

/// `written` with the marks around all of it, where it marks no part.
fn marked(written: &str) -> String {
    if written.starts_with('«') {
        written.to_owned()
    } else {
        format!("«{written}»")
    }
}

/// Where a type stands by itself, and inside another.
const PLACES: [&str; 5] = [
    "function void f(§ a) { }\n",
    "function § f() { return f() }\n",
    "record R { § a; string b }\n",
    "union U = A(§ a) | B\n",
    "function void f(List<Map<string, §>> l) { }\n",
];

#[test]
fn an_unknown_type_inside_one_of_another_language_has_an_error_of_its_own() {
    for (written, expected) in around("Ordr") {
        let marked = marked(written).replace('§', "«Ordr»");
        for place in PLACES {
            let file = place.replace('§', &marked);
            println!("{file}");
            assert_errors(&[(PATH, &file)], &[expected.clone(), no_type("Ordr")]);
        }
    }
}

#[test]
fn a_declared_type_inside_one_of_another_language_has_no_error() {
    for (written, expected) in around("Order") {
        let marked = marked(written).replace('§', "Order");
        for place in PLACES {
            let file = format!(
                "{}record Order {{ number n }}\n",
                place.replace('§', &marked)
            );
            println!("{file}");
            assert_errors(&[(PATH, &file)], std::slice::from_ref(&expected));
        }
    }
}

/// The parser refuses `Ordr[]` and `Ordr | null` whole, so that's the one error until it's mended.
#[test]
fn an_unknown_type_in_typescripts_marks_is_reported_once_the_marks_are_mended() {
    for (written, laros) in [("§[]", "List<§>"), ("§ | null", "§?")] {
        for place in PLACES {
            for name in ["Ordr", "Order"] {
                let [written, laros] = [written, laros].map(|text| text.replace('§', name));
                let declared = "record Order { number n }\n";
                let file = place.replace('§', &format!("«{written}»"));
                println!("{file}");
                assert_errors(
                    &[(PATH, &format!("{file}{declared}"))],
                    &[as_in_typescript(&written, &laros)],
                );
            }
            let mended = place.replace('§', &laros.replace('§', "«Ordr»"));
            assert_errors(&[(PATH, &mended)], &[no_type("Ordr")]);
            let right = place.replace('§', &laros.replace('§', "Order"));
            assert_no_errors(&[(PATH, &format!("{right}record Order {{ number n }}\n"))]);
        }
    }
}

/// A type of the file's own is never renamed in what an error around it writes out, and neither is a
/// type parameter.
#[test]
fn a_type_of_yours_with_the_name_of_one_of_reacts_stays_in_the_advice_for_its_list() {
    for name in [
        "ChangeEvent",
        "FormEvent",
        "ReactNode",
        "FC",
        "CSSProperties",
    ] {
        let own = [write_instead("Array", &format!("List<{name}>"))];
        let declared = format!("record {name} {{ string s }}\n");
        assert_errors(
            &[(
                PATH,
                &format!("function void f(«Array<{name}>» a) {{ }}\n{declared}"),
            )],
            &own,
        );
        assert_errors(
            &[
                ("lib/b.lr", &format!("export {declared}")),
                (
                    PATH,
                    &format!(
                        "import {{ {name} }} from \"./b\"\nfunction void f(«Array<{name}>» a) {{ }}\n"
                    ),
                ),
            ],
            &own,
        );
        assert_errors(
            &[(
                PATH,
                &format!("function void f<{name}>(«Array<{name}>» a) {{ }}\n"),
            )],
            &own,
        );
    }
}
