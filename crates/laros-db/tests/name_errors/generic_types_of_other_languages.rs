//! `Vec<T>` is `List<T>`, `Record<K, V>` is `Map<K, V>` and `Readonly<T>` is `T`, while `Partial<T>`,
//! `Pick<T, …>` and `Omit<T, …>` "make a type out of another, which Laros doesn't do". "The error marks
//! the name alone", so what such a type holds is looked up as ever, and has errors of its own. "A program
//! may well have a type of its own called" `Record` or `Vec`, so "with no type arguments behind it, such a
//! name is an unknown type like any other", and "a type of yours with such a name is found first, as ever"
//! (Language specification → Declarations → Scope).

use laros_diagnostics::{messages::S072, words::Place};

use crate::{
    Expected, assert_errors, assert_no_errors, error, joined_types, no_foreign_type, no_type,
    of_word, sign_behind,
};

const PATH: &str = "lib/a.lr";

/// Types with names of other languages in them, each marked.
const MARKED: [&str; 47] = [
    "«Vec»<string>",
    "«Vec»<«int»>",
    "«Vec»<«Vec»<User>>",
    "«Vec»<«Vec»<«int»>>",
    "«ArrayList»<User?>",
    "«Record»<string, number>",
    "«Record»<«str», «Array»<«int»>>",
    "«Record»<«String», «Vec»<«int»>>",
    "«Dict»<«str», «int»>",
    "«Dict»<«str», («int») => «bool»>",
    "«Dictionary»<string, «Vec»<«bool»>>",
    "«HashMap»<«String», User>",
    "«HashMap»<«String», «HashSet»<«int»>>",
    "«HashSet»<«char»>",
    "«ArrayList»<«Dictionary»<string, User>>",
    "«Readonly»<User>",
    "«Readonly»<«int»>",
    "«Readonly»<User?>",
    "«Readonly»<«Vec»<User>>",
    "«Readonly»<«Readonly»<User>>",
    "«Readonly»<«Record»<string, User>>",
    "«Readonly»<(«int») => «str»>",
    "«Vec»<«Readonly»<User>?>",
    "«Vec»<«Readonly»<((«int») => «str»)?>>",
    "«Partial»<User>",
    "«Pick»<User, User>",
    "«Omit»<User, User, User>",
    "«Partial»<«Vec»<«int»>>",
    "«Option»<User>",
    "«Optional»<«int»>",
    // Nobody declares the `Ordr`.
    "«Vec»<«Ordr»>",
    "«Record»<string, «Ordr»>",
    "«Readonly»<«Ordr»>",
    "«Pick»<«int», «Ordr»>",
    // With another number of them than the type takes there.
    "«Vec»<User, User>",
    "«Record»<User>",
    "«Dict»<User, User, User>",
    "«Readonly»<User, «Vec»<«int»>, «Ordr»>",
    "«ArrayList»<User, «Ordr»>",
    // Nobody calls a type of their own like this, so it needs none.
    "«Array»",
    "«ArrayList»",
    "«HashMap»",
    "«HashSet»",
    // With a `?` behind it, and in a type of Laros's own.
    "«Readonly»<User>?",
    "«HashSet»<User>?",
    "Map<string, «Vec»<«int»>>?",
    "Set<List<«Partial»<User>>>",
];

/// The names that a program may well have itself, and only miss the import of.
const MAYBE_YOURS: [&str; 13] = [
    "Vec",
    "Record",
    "Dict",
    "Dictionary",
    "Readonly",
    "Partial",
    "Pick",
    "Omit",
    "Option",
    "Optional",
    "Dispatch",
    "MouseEventHandler",
    "ChangeEventHandler",
];

/// Where a type stands by itself, and inside another.
const PLACES: [&str; 9] = [
    "function void f(§ a) { }\n",
    "function § f() { return f() }\n",
    "record R { § a; string b }\n",
    "union U = A(§ a) | B\n",
    "function void f(((§) => number) a) { }\n",
    "function List<number> f(List<User> l) { return l.map((§ a) => 1) }\n",
    "record R { List<§> a }\n",
    "record R { Map<string, §>? a }\n",
    "function void f(Set<Map<string, List<§>>> a) { }\n",
];

/// The error of each type's name that's marked in `written`: `Ordr` is declared nowhere, and any other is
/// another language's.
pub(crate) fn errors_of_names(written: &str) -> Vec<Expected> {
    let marked = written.split('«').skip(1);
    marked
        .map(|rest| match rest.split_once('»').expect("a mark's end").0 {
            "Ordr" => no_type("Ordr"),
            name => no_foreign_type(name.strip_prefix("React.").unwrap_or(name)),
        })
        .collect()
}

/// Asserts that `written`, a type with marks in it, has the errors `expected` in every place, and no other.
#[track_caller]
pub(crate) fn assert_in_every_place(written: &str, expected: &[Expected]) {
    for place in PLACES {
        let file = format!(
            "{}record User {{ string name; string id }}\n",
            place.replace('§', written)
        );
        println!("{file}");
        assert_errors(&[(PATH, &file)], expected);
    }
}

#[test]
fn each_name_of_another_language_in_a_type_has_the_error_of_its_row() {
    for written in MARKED {
        assert_in_every_place(written, &errors_of_names(written));
    }
}

/// The parser refuses the `|` between the types, with an error of its own. A line shows one error, so that's the
/// one about the name before it.
#[test]
fn a_map_with_values_of_two_types_is_told_of_the_union_once_its_name_is_right() {
    for name in ["Record", "Dict", "Dictionary", "HashMap"] {
        let written = format!("«{name}»<string, string | number>");
        assert_in_every_place(&written, &[no_foreign_type(name)]);
    }
    assert_in_every_place("Map<string, string «|» number>", &[joined_types()]);
}

#[test]
fn such_a_name_without_type_arguments_may_be_a_type_to_import() {
    for name in MAYBE_YOURS {
        assert_in_every_place(&format!("«{name}»"), &[no_type(name)]);
    }
    assert_in_every_place("«option»", &[no_type("option")]);
}

/// React's `ChangeEventHandler` is a type. A `saveEventHandler` may be a function of the program's own, so it's
/// none of React's, and has the error of any other name there.
#[test]
fn a_lowercase_name_that_ends_like_reacts_handlers_is_none_of_reacts_types() {
    assert_in_every_place(
        "«ChangeEventHandler»<string>",
        &[no_foreign_type("ChangeEventHandler")],
    );
    for (file, expected) in [
        (
            "function void f(«saveEventHandler»<string> a) { }\n",
            no_type("saveEventHandler"),
        ),
        ("«saveEventHandler save()»\n", error(S072::Unfinished {})),
    ] {
        assert_errors(&[(PATH, file)], &[expected]);
    }
}

/// What the parser refuses in such a type has the parser's error, and nothing in it is looked up. The
/// name before it is the line's first mistake, so it's told first.
#[test]
fn a_part_that_the_parser_refuses_is_told_once_the_name_before_it_is_right() {
    for (name, laros, args, refused) in [
        (
            "Record",
            "Map",
            "<string, int«[]»>",
            sign_behind("int«[]»", "List<int>"),
        ),
        (
            "Record",
            "Map",
            "<User«[]», number>",
            sign_behind("User«[]»", "List<User>"),
        ),
        (
            "ArrayList",
            "List",
            "<List<User «| null»>?>",
            sign_behind("User «| null»", "User?"),
        ),
    ] {
        let unmarked = args.replace(['«', '»'], "");
        assert_in_every_place(&format!("«{name}»{unmarked}"), &[no_foreign_type(name)]);
        assert_in_every_place(&format!("{laros}{args}"), &[refused]);
    }
}

/// What a type that nobody declared is given is looked up as ever.
#[test]
fn a_mistake_inside_the_arguments_of_an_unknown_type_is_an_error_too() {
    assert_errors(
        &[(PATH, "function void f(«Shelf»<«int», «Ordr»> a) { }\n")],
        &[no_type("Shelf"), no_foreign_type("int"), no_type("Ordr")],
    );
}

/// A name that a mistake in its declaration lost may be the project's own as well.
#[test]
fn a_type_of_yours_whose_declaration_has_a_mistake_is_found() {
    assert_errors(
        &[(
            PATH,
            "«class» Vec<T> { T first }\nfunction void f(Vec<string> a, «Array»<Vec<string>> b) { }\n",
        )],
        &[
            of_word("class", Place::Declaration),
            no_foreign_type("Array"),
        ],
    );
}

/// Declared here, imported, or a type parameter: with any number of type arguments it's the
/// project's own.
#[test]
fn a_generic_type_of_yours_with_such_a_name_is_found_first() {
    for name in MAYBE_YOURS
        .into_iter()
        .chain(["ArrayList", "HashMap", "HashSet"])
    {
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
            // Inside another language's type too.
            assert_errors(
                &[(
                    PATH,
                    &format!("{declared}function void g(«Array»<{name}{args}> a) {{ }}\n"),
                )],
                &[no_foreign_type("Array")],
            );
            assert_no_errors(&[(PATH, &format!("{declared}{used}"))]);
            assert_no_errors(&[
                ("lib/b.lr", declared.as_str()),
                (PATH, &format!("import {{ {name} }} from \"./b\"\n{used}")),
            ]);
        }
        assert_no_errors(&[(
            PATH,
            &format!("function {name} f<{name}>({name} a, List<{name}> b) {{ return a }}\n"),
        )]);
    }
}
