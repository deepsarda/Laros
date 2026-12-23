//! Java's, C#'s, Rust's and TypeScript's types that hold others get Laros's own name too, "since
//! importing it would never help": `Record<K, V>` is `Map<K, V>`, and `Partial<T>` makes "a type
//! out of another, which Laros doesn't do" (Language specification → Declarations → Scope). The
//! table of types_and_names_in_every_place has each of them in every place; these are the types
//! inside one another, and "a type of yours with such a name is found first, as ever".

use laros_diagnostics::Code;

use crate::types_of_other_languages::write_instead;
use crate::{Expected, assert_errors, assert_no_errors, error, no_type};

fn made_out_of_another(name: &str) -> Expected {
    error(
        Code::F034,
        &format!("no type named {name} is declared or imported"),
        "Declare a record with the fields it has.",
    )
}

/// The error is at the whole type and so is its advice, so what that mends inside is no other.
#[test]
fn types_inside_one_another_are_one_error_that_writes_them_all_in_laros() {
    for (written, name, laros) in [
        ("Vec<Vec<int>>", "Vec", "List<List<number>>"),
        (
            "Record<String, Vec<int>>",
            "Record",
            "Map<string, List<number>>",
        ),
        (
            "HashMap<String, HashSet<int>>",
            "HashMap",
            "Map<string, Set<number>>",
        ),
        ("Array<Record<string, R>>", "Array", "List<Map<string, R>>"),
        (
            "ArrayList<Dictionary<string, R>>",
            "ArrayList",
            "List<Map<string, R>>",
        ),
        ("Readonly<Record<string, R>>", "Readonly", "Map<string, R>"),
        ("Readonly<Readonly<R>>", "Readonly", "R"),
        (
            "Dict<str, (int) => bool>",
            "Dict",
            "Map<string, (number) => boolean>",
        ),
    ] {
        for source in [
            format!("function void f(«{written}» a) {{ }}\nrecord R {{ string s }}\n"),
            format!("record R {{ «{written}» a }}\n"),
            format!("record R {{ string s }}\nfunction «{written}» f() {{ return f() }}\n"),
        ] {
            println!("{source}");
            assert_errors(&[("lib/a.lr", &source)], &[write_instead(name, laros)]);
        }
    }
}

/// Inside a type of Laros's own, only the part of another language is the mistake.
#[test]
fn a_type_inside_one_of_laross_own_is_an_error_at_that_type_alone() {
    assert_errors(
        &[(
            "lib/a.lr",
            "record R {\n  Map<string, «Vec<int>»>? a\n  List<«Record<string, R>»> b\n  «HashSet<R>»? c\n  List<«Partial<R>»> d\n}\n",
        )],
        &[
            write_instead("Vec", "List<number>"),
            write_instead("Record", "Map<string, R>"),
            write_instead("HashSet", "Set<R>"),
            made_out_of_another("Partial"),
        ],
    );
}

/// What the advice leaves as it is still has its own mistake.
#[test]
fn an_unknown_type_inside_one_of_another_language_is_an_error_too() {
    assert_errors(
        &[(
            "lib/a.lr",
            "function void f(«Record<string, «Ordr»>» a) { }\n",
        )],
        &[
            write_instead("Record", "Map<string, Ordr>"),
            no_type("Ordr"),
        ],
    );
}

#[test]
fn a_type_of_yours_that_holds_others_is_found_before_another_languages() {
    for (name, takes) in [
        ("Vec", 1),
        ("ArrayList", 1),
        ("HashSet", 1),
        ("Readonly", 1),
        ("Partial", 1),
        ("Record", 2),
        ("Dict", 2),
        ("Dictionary", 2),
        ("HashMap", 2),
        ("Pick", 2),
        ("Omit", 2),
    ] {
        let (parameters, arguments) = if takes == 1 {
            ("<T>", "<string>")
        } else {
            ("<T, U>", "<string, number>")
        };
        let declared = format!("record {name}{parameters} {{ T first }}\n");
        let used = format!(
            "function string f({name}{arguments} a, List<{name}{arguments}> b) {{ return a.first }}\n"
        );
        assert_no_errors(&[("lib/a.lr", &format!("{declared}{used}"))]);
        assert_no_errors(&[
            ("lib/b.lr", &format!("export {declared}")),
            (
                "lib/a.lr",
                &format!("import {{ {name} }} from \"./b\"\n{used}"),
            ),
        ]);
        // One that holds nothing, and a type parameter.
        assert_no_errors(&[(
            "lib/a.lr",
            &format!("record {name} {{ string s }}\nfunction {name} f({name} a) {{ return a }}\n"),
        )]);
        assert_no_errors(&[(
            "lib/a.lr",
            &format!("function {name} f<{name}>({name} a) {{ return a }}\n"),
        )]);
    }
}
