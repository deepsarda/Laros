//! Each type of the standard library with an `impl` and with a dot behind it: "Built-in types … can't get an `impl`"
//! (Language specification → Types → Interfaces → Where an impl block goes, rule 1), and "a dotted name is a type from an
//! npm package or from `dom`" (Language specification → Types → Writing types, rule 6).

use laros_base::ItemKind;
use laros_diagnostics::Message;
use laros_diagnostics::messages::{F007, F061, T002, T005};
use laros_hir::{LibraryFile, StdId};

use crate::each_name_of_the_library_as_a_type::{
    COMPONENTS, IN_FRONT_OF_A_DOT, TYPES, TYPES_WITH_OTHERS,
};
use crate::marked_rows::{Around, assert_one_error_each, assert_rows};

const LIBRARY: Around<'_> = Around {
    path: "lib/a.lr",
    above: "interface Named { function string name() }\nrecord Own {}\n",
    beside: &[],
};

const METHODS: &str = "{ function string name() { return \"a\" } }";

/// The types of the library whose names start with a capital.
fn types() -> Vec<&'static str> {
    let with_others = TYPES_WITH_OTHERS.map(|(_, name, ..)| name);
    let mut names = [&TYPES[..], &with_others].concat();
    names.retain(|name| name.starts_with(char::is_uppercase));
    names
}

/// Whether a library file declares `name` as a union, which has its cases behind its dot.
fn is_a_union(name: &str) -> bool {
    let id = StdId::all().find(|id| id.name() == name).expect("its row");
    LibraryFile::declaration(id).is_some_and(|item| item.key.kind == ItemKind::Union)
}

#[test]
fn no_type_of_the_library_has_another_one_in_it() {
    let without_cases = types().into_iter().filter(|name| !is_a_union(name));
    let rows = without_cases.map(|of| {
        let says = T002::NothingInIt { name: "Foo", of };
        (
            format!("function void show(«{of}.Foo» value) {{}}"),
            says.into(),
        )
    });
    assert_one_error_each(LIBRARY, &rows.collect::<Vec<_>>());

    let kind = "a module";
    let rows = IN_FRONT_OF_A_DOT.map(|of| {
        let name = format!("{of}.Foo");
        let row = format!("function void show(«{name}» value) {{}}");
        (row, T002::AnythingElse { name, kind }.into())
    });
    assert_one_error_each(LIBRARY, &rows);
}

#[test]
fn a_case_of_a_library_union_is_no_type() {
    let cases = [
        ("OutboxState", "Sent"),
        ("HttpError", "Timeout"),
        ("Weekday", "Monday"),
    ];
    let wrong = cases.map(|(union, case)| {
        let name = format!("{union}.{case}");
        let row = format!("function void show(«{name}» value) {{}}");
        (row, T002::Case { name, union }.into())
    });
    assert_one_error_each(LIBRARY, &wrong);
    let right = cases.map(|(union, _)| format!("function void show({union} value) {{}}"));
    assert_rows(
        LIBRARY,
        right.iter().map(|row| (row.as_str(), vec![])).collect(),
    );
}

#[test]
fn a_type_of_the_library_takes_no_impl() {
    let rows = types().into_iter().flat_map(|name| {
        let says = || Message::from(F061::BuiltIn { name });
        [
            (format!("impl «{name}» {METHODS}"), says()),
            (format!("impl Named for «{name}» {METHODS}"), says()),
        ]
    });
    assert_one_error_each(LIBRARY, &rows.collect::<Vec<_>>());
    let right = format!("impl Named for Own {METHODS}");
    assert_rows(LIBRARY, vec![(&right, vec![])]);
}

#[test]
fn an_impl_for_a_component_or_a_module_of_the_library_says_what_it_is() {
    let components = COMPONENTS.map(|name| (name, "a built-in component"));
    let modules = IN_FRONT_OF_A_DOT.map(|name| (name, "a module"));
    let names = components.iter().chain(&modules);
    let rows = names.flat_map(|&(name, kind)| {
        let says = || Message::from(T005::NotAType { name, kind });
        [
            (format!("«impl {name} {METHODS}»"), says()),
            (format!("«impl Named for {name} {METHODS}»"), says()),
        ]
    });
    assert_one_error_each(LIBRARY, &rows.collect::<Vec<_>>());
}

/// In code, `Optimistic` is what's meant.
#[test]
fn a_module_is_the_advice_for_its_misspelled_name_in_front_of_a_dot() {
    let (name, near) = ("Optimistik", "Optimistic");
    let row = "function void show() { log.info(\"seen\", it: «Optimistik».create(1)) }";
    assert_rows(LIBRARY, vec![(row, vec![F007::Near { name, near }.into()])]);
}
