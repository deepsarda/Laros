//! `Vec<T>` is `List<T>`, `Record<K, V>` is `Map<K, V>` and `Readonly<T>` is `T`, while `Partial<T>`,
//! `Pick<T, …>` and `Omit<T, …>` "make a type out of another, which Laros doesn't do". "A type of
//! yours with such a name is found first, as ever" (Language specification → Declarations →
//! Scope). So without the type arguments that such a type takes, it may be one of the project's own
//! that isn't imported yet, and its error is the one for any unknown type. The last four are plainly
//! TypeScript's with any type arguments at all.

use laros_diagnostics::Code;

use crate::types_of_other_languages::write_instead;
use crate::{Expected, assert_errors, assert_no_errors, error, no_type};

const PATH: &str = "lib/a.lr";

/// A type of another language's, and the whole of it in Laros.
const NAMED: [(&str, &str); 22] = [
    ("Vec<string>", "List<string>"),
    ("Vec<int>", "List<number>"),
    ("Vec<Vec<User>>", "List<List<User>>"),
    ("ArrayList<User?>", "List<User?>"),
    ("Record<string, number>", "Map<string, number>"),
    ("Record<str, Array<int>>", "Map<string, List<number>>"),
    ("Dict<str, int>", "Map<string, number>"),
    (
        "Dictionary<string, Vec<bool>>",
        "Map<string, List<boolean>>",
    ),
    ("HashMap<String, User>", "Map<string, User>"),
    ("HashSet<char>", "Set<string>"),
    ("Readonly<User>", "User"),
    ("Readonly<int>", "number"),
    ("Readonly<Vec<User>>", "List<User>"),
    ("Readonly<Readonly<User>>", "User"),
    // What allows `null` still does, and only once.
    ("Readonly<User?>", "User?"),
    ("Vec<Readonly<User?>>", "List<User?>"),
    ("Vec<Readonly<User>?>", "List<User?>"),
    ("Vec<Readonly<User?>?>", "List<User?>"),
    // The `?` of `(number) => string?` is its return type's, so one of the whole type stands after
    // parentheses.
    ("Readonly<(int) => str>", "(number) => string"),
    ("Vec<Readonly<(int) => str>>", "List<(number) => string>"),
    (
        "Vec<Readonly<(int) => str>?>",
        "List<((number) => string)?>",
    ),
    (
        "Vec<Readonly<((int) => str)?>>",
        "List<((number) => string)?>",
    ),
];

/// Each with no type arguments, and those that hold something also with a number of them that the
/// type never takes.
const NOT_AS_IT_IS_THERE: [(&str, &[&str]); 8] = [
    ("Vec", &["", "<User, User>"]),
    ("Record", &["", "<User>", "<User, User, User>"]),
    ("Dict", &["", "<User>", "<User, User, User>"]),
    ("Dictionary", &["", "<User>", "<User, User, User>"]),
    ("Readonly", &[""]),
    ("Partial", &[""]),
    ("Pick", &[""]),
    ("Omit", &[""]),
];

/// Where a type stands by itself, and inside another.
const PLACES: [&str; 9] = [
    "function void f(§ a) { }\n",
    "function § f() { return f() }\n",
    "record R { § a; string b }\n",
    "union U = A(§ a) | B\n",
    "function void f(((§) => number) a) { }\n",
    "function void f(List<User> l) { l.map((§ a) => 1) }\n",
    "record R { List<§> a }\n",
    "record R { Map<string, §>? a }\n",
    "function void f(Set<Map<string, List<§>>> a) { }\n",
];

/// Asserts that `written` in every place is `expected` alone.
#[track_caller]
pub(crate) fn assert_one_error(written: &str, expected: &Expected) {
    for place in PLACES {
        let file = format!(
            "{}record User {{ string name; string id }}\n",
            place.replace('§', &format!("«{written}»"))
        );
        println!("{file}");
        assert_errors(&[(PATH, &file)], std::slice::from_ref(expected));
    }
}

fn name_of(written: &str) -> &str {
    written.split('<').next().expect("a name")
}

#[test]
fn a_generic_type_of_another_language_is_told_whole_in_laros() {
    for (written, laros) in NAMED {
        assert_one_error(written, &write_instead(name_of(written), laros));
    }
}

/// The advice goes in the type's place, before the `?` that's written after it: `(number) =>
/// string?` would be a function that may give no string, and `User??` is no type.
#[test]
fn the_advice_for_a_readonly_type_fits_before_a_question_mark() {
    for (written, laros) in [
        ("Readonly<User>", "User"),
        ("Readonly<User?>", "User"),
        ("Readonly<(int) => str>", "((number) => string)"),
        ("Readonly<((int) => str)?>", "((number) => string)"),
        ("Readonly<Vec<User?>>", "List<User?>"),
    ] {
        for place in PLACES {
            let file = format!(
                "{}record User {{ string name; string id }}\n",
                place.replace('§', &format!("«{written}»?"))
            );
            println!("{file}");
            assert_errors(&[(PATH, &file)], &[write_instead("Readonly", laros)]);
        }
    }
}

/// A map whose keys are a declared union is a better map than one with any `string` for a key, so
/// the error is the one for the texts alone, which says to declare it.
#[test]
fn a_map_with_a_few_texts_for_its_keys_is_told_to_declare_a_union_of_them() {
    let union = error(
        Code::S153,
        "`\"x\" | \"y\"` isn't a type: `|` joins types only where a `union` is declared",
        "Declare it at the file's top level, like `union Value = X | Y`, and write `Value` here.",
    );
    for name in ["Record", "Dict", "Dictionary", "HashMap", "Map"] {
        for place in PLACES {
            let file = format!(
                "{}record User {{ string name; string id }}\n",
                place.replace('§', &format!("{name}<«\"x\" | \"y\"», number>"))
            );
            println!("{file}");
            assert_errors(&[(PATH, &file)], std::slice::from_ref(&union));
        }
    }
}

fn declare_a_record(name: &str) -> Expected {
    error(
        Code::F034,
        &format!("no type named {name} is declared or imported"),
        "Declare a record with the fields it has.",
    )
}

#[test]
fn a_type_made_out_of_another_is_told_to_be_a_record_with_any_number_of_arguments() {
    for name in ["Partial", "Pick", "Omit"] {
        for args in ["<User>", "<User, User>", "<User, User, User>"] {
            assert_one_error(&format!("{name}{args}"), &declare_a_record(name));
        }
    }
}

/// The advice writes nothing of the types inside, so a mistake there is still one of its own.
#[test]
fn a_mistake_inside_a_type_made_out_of_another_is_an_error_too() {
    assert_errors(
        &[(
            PATH,
            "function void f(«Partial<«Vec<int>»>» a, «Pick<«int», «Ordr»>» b) { }\n",
        )],
        &[
            declare_a_record("Partial"),
            write_instead("Vec", "List<number>"),
            declare_a_record("Pick"),
            write_instead("int", "number"),
            no_type("Ordr"),
        ],
    );
}

/// `Readonly` takes one type, which is what stays of it.
#[test]
fn a_readonly_type_with_too_many_arguments_is_told_the_first_of_them() {
    for (written, laros) in [
        ("Readonly<User, User>", "User"),
        ("Readonly<User?, string, number>", "User?"),
        ("Readonly<Vec<int>, User>", "List<number>"),
        ("Vec<Readonly<User, string>>", "List<User>"),
    ] {
        assert_one_error(written, &write_instead(name_of(written), laros));
    }
}

/// "What the advice already writes is no error of its own", and neither is what it leaves out,
/// however deep the mistake is.
#[test]
fn a_mistake_in_what_the_advice_leaves_out_adds_no_error() {
    for (written, laros) in [
        ("Readonly<User, Vec<int>>", "User"),
        ("Readonly<User, Ordr>", "User"),
        ("Readonly<User, Partial<int>, Vec<Ordr>>", "User"),
        (
            "Readonly<Vec<int>, List<Map<str, Vec<Ordr>>>>",
            "List<number>",
        ),
        ("Vec<Readonly<User, Vec<int>>>", "List<User>"),
        (
            "Record<str, Readonly<User?, List<Ordr>>>",
            "Map<string, User?>",
        ),
        // Nobody's own name, with a type more than Laros's takes.
        ("ArrayList<User, Ordr>", "List<User>"),
        ("HashMap<String, User, Vec<Ordr>>", "Map<string, User>"),
    ] {
        assert_one_error(written, &write_instead(name_of(written), laros));
    }
}

#[test]
fn such_a_name_without_the_arguments_it_takes_there_may_be_a_type_to_import() {
    for (name, all_args) in NOT_AS_IT_IS_THERE {
        for args in all_args {
            assert_one_error(&format!("{name}{args}"), &no_type(name));
        }
    }
}

/// The advice would have to write that part out, so its error comes first, and the other one when
/// that's mended.
#[test]
fn a_type_with_a_part_that_the_parser_refuses_has_the_parsers_error_alone() {
    let typescript = |written: &str, laros: &str| {
        error(
            Code::S152,
            &format!("`{written}` is how TypeScript writes this type"),
            &format!("Write `{laros}`."),
        )
    };
    let record = error(
        Code::S172,
        "`{ id: string }` isn't a type: a record is declared, and has a name",
        "Declare it at the file's top level, like `record Value { string id }`, and write `Value` here.",
    );
    for (written, expected) in [
        (
            "Record<string, «int[]»>",
            typescript("int[]", "List<number>"),
        ),
        ("Record<«User[]», int>", typescript("User[]", "List<User>")),
        ("Vec<«{ id: string }»>", record),
        ("Readonly<«User[]»>", typescript("User[]", "List<User>")),
        (
            "Vec<Readonly<List<«User | null»>?>>",
            typescript("User | null", "User?"),
        ),
    ] {
        for place in PLACES {
            let file = format!(
                "{}record User {{ string name; string id }}\n",
                place.replace('§', written)
            );
            println!("{file}");
            assert_errors(&[(PATH, &file)], std::slice::from_ref(&expected));
        }
    }
}

/// What such a name is given is looked up as ever.
#[test]
fn a_mistake_inside_the_arguments_of_an_unknown_type_is_an_error_too() {
    assert_errors(
        &[(PATH, "function void f(«Vec<«int», «Ordr»>» a) { }\n")],
        &[
            no_type("Vec"),
            write_instead("int", "number"),
            no_type("Ordr"),
        ],
    );
}

/// `HashMap` and its like are nobody's own names, so the advice shows what they take.
/// The advice to write `Ordr` leads to a name that's found nowhere.
#[test]
fn an_unknown_type_that_the_advice_for_another_languages_type_keeps_has_its_own_error() {
    for (written, name, laros) in [
        ("Readonly<«Ordr»>", "Readonly", "Ordr"),
        ("Readonly<«Ordr», Vec<int>>", "Readonly", "Ordr"),
        ("Vec<Readonly<«Ordr»>>", "Vec", "List<Ordr>"),
    ] {
        println!("{written}");
        assert_errors(
            &[(PATH, &format!("function void f(«{written}» a) {{ }}\n"))],
            &[write_instead(name, laros), no_type("Ordr")],
        );
    }
}

#[test]
fn a_collection_with_no_arguments_is_told_an_example() {
    for (name, laros) in [
        ("Array", "List<string>"),
        ("ArrayList", "List<string>"),
        ("HashSet", "Set<string>"),
        ("HashMap", "Map<string, string>"),
    ] {
        let expected = error(
            Code::F034,
            &format!("no type named {name} is declared or imported"),
            &format!("Write the type it holds, as in `{laros}`."),
        );
        assert_one_error(name, &expected);
    }
}

/// A name that a mistake in its declaration lost may be the project's own as well, so no advice
/// changes it.
#[test]
fn a_type_of_yours_whose_declaration_has_a_mistake_is_not_renamed() {
    assert_errors(
        &[(
            PATH,
            "«class» Vec<T> { T first }\nfunction void f(Vec<string> a, «Array<Vec<string>>» b) { }\n",
        )],
        &[
            error(
                Code::S156,
                "Laros has no `class`",
                "Write a record, like record Vec<T> { … } for its data, and function … name<T>(Vec<T> vec) \
                 { … } for each of its methods.",
            ),
            write_instead("Array", "List<Vec<string>>"),
        ],
    );
}

/// Declared here, imported, or a type parameter: with any number of type arguments it's the
/// project's own.
#[test]
fn a_generic_type_of_yours_with_such_a_name_is_found_first() {
    let names = NAMED.iter().map(|(written, _)| *written);
    for name in names.map(name_of).chain(["Partial", "Pick", "Omit"]) {
        println!("{name}");
        for (params, args) in [
            ("", ""),
            ("<T>", "<string>"),
            ("<A, B>", "<string, number>"),
        ] {
            let used = format!(
                "function {name}{args} f({name}{args} a, List<{name}{args}> b) {{ return a }}\n"
            );
            let declared = format!("record {name}{params} {{ string s }}\n");
            // Nor is it renamed in what an error writes out.
            assert_errors(
                &[(
                    PATH,
                    &format!("{declared}function void g(«Array<{name}{args}>» a) {{ }}\n"),
                )],
                &[write_instead("Array", &format!("List<{name}{args}>"))],
            );
            assert_no_errors(&[(PATH, &format!("{declared}{used}"))]);
            assert_no_errors(&[
                ("lib/b.lr", &format!("export {declared}")),
                (PATH, &format!("import {{ {name} }} from \"./b\"\n{used}")),
            ]);
        }
        assert_no_errors(&[(
            PATH,
            &format!("function {name} f<{name}>({name} a, List<{name}> b) {{ return a }}\n"),
        )]);
    }
}
