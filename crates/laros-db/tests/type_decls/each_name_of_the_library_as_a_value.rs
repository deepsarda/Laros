//! Each name of the standard library that stands where a value goes, alone and called: `string a = redirect`, `Image()`.
//! A function is a value of its type (Language specification → Types → Function types, rule 6), and a component, a type
//! and a name that ships later are none. The modules are in `type_infer/names_of_modules_as_values.rs`.

use std::collections::BTreeMap;

use laros_diagnostics::Message;
use laros_diagnostics::messages::{S035, T010, T015};
use laros_hir::StdId;

use crate::each_name_of_the_library_as_a_type::{COMPONENTS, FUNCTIONS};
use crate::marked_rows::{Around, assert_one_error_each, assert_rows};
use crate::{file_diags_rendered, make_db};

const SERVER: Around<'_> = Around {
    path: "lib/a.server.lr",
    above: "",
    beside: &[],
};
const TEST: Around<'_> = Around {
    path: "tests/a.test.lr",
    ..SERVER
};

/// Each function with its type: "A function with options is a value without them". A `…` is what only a call says, and
/// it's left out in `< >`.
const TYPES_OF_FUNCTIONS: [(&str, &str); 13] = [
    ("draftOf", "(Async) => Async"),
    ("link", "(LinkRel, Link) => void"),
    ("meta", "(string, string) => void"),
    ("navigate", "(Link) => void"),
    ("panic", "(string) => never"),
    ("prefetch", "(Async) => void"),
    ("redirect", "(Link) => never"),
    ("regex", "(string) => Regex"),
    ("render", "(Markup) => Screen"),
    ("request", "(Link) => HttpResponse"),
    ("same", "(…, …) => boolean"),
    ("sleep", "(Duration) => void"),
    ("untrack", "(…) => …"),
];

/// Those whose type goes by what each call gives them.
const TYPED_BY_THE_CALL: [&str; 4] = ["action", "formFor", "report", "send"];

/// They never give anything back.
const NEVER_BACK: [&str; 2] = ["todo", "unreachable"];

fn no_text(found: &str) -> Message {
    let expected = "string";
    T010::Mismatch { found, expected }.into()
}

/// What's said about a name that ships later.
fn later(name: &str) -> Message {
    match name {
        "Component" => S035::Component {}.into(),
        "hreflang" | "messages" | "t" => S035::Messages { word: name }.into(),
        _ => S035::Type { name }.into(),
    }
}

const LATER_IN_CODE: [&str; 6] = ["Component", "Locale", "hreflang", "latest", "messages", "t"];

/// Asserts that a function has only the error `says` for each of `names`, which stands at the `§` of the marked `value`.
#[track_caller]
fn assert_at_each_name(value: &str, names: &[&str], says: impl Fn(&str) -> Message) {
    let rows = names.iter().map(|name| {
        let value = value.replace('§', name);
        let row = format!("function void show() {{ string a = {value} }}");
        (row, says(name))
    });
    assert_one_error_each(TEST, &rows.collect::<Vec<_>>());
}

#[test]
fn each_function_of_the_library_is_in_one_of_these_lists() {
    let with_types = TYPES_OF_FUNCTIONS.map(|(name, _)| name);
    let later = LATER_IN_CODE
        .into_iter()
        .filter(|name| FUNCTIONS.contains(name));
    let mut listed = [&with_types[..], &TYPED_BY_THE_CALL, &NEVER_BACK].concat();
    listed.extend(later);
    listed.sort_unstable();
    assert_eq!(listed, FUNCTIONS);
}

#[test]
fn a_function_of_the_library_is_no_text_but_a_function() {
    let names = TYPES_OF_FUNCTIONS.map(|(name, _)| name);
    let types = BTreeMap::from(TYPES_OF_FUNCTIONS);
    assert_at_each_name("«§»", &names, |name| no_text(types[name]));
    // As with one of your own.
    let keep = "function T keep<T>(T it) { return it }\nfunction void show() { string a = «keep» }";
    assert_rows(TEST, vec![(keep, vec![no_text("(…) => …")])]);
    assert_at_each_name("«§»", &TYPED_BY_THE_CALL, no_text);
    assert_at_each_name("«§»", &NEVER_BACK, |value| {
        T010::NotCalled { value }.into()
    });
}

#[test]
fn a_component_of_the_library_is_no_value_and_cant_be_called() {
    assert_at_each_name("«§»", &COMPONENTS, no_text);
    assert_at_each_name("«§()»", &COMPONENTS, |found| {
        T015::NotCallable { found }.into()
    });
}

#[test]
fn a_name_that_ships_later_says_so_in_code_too() {
    for value in ["«§»", "«§»()", "«§»(\"en\")", "«§».code"] {
        assert_at_each_name(value, &LATER_IN_CODE, later);
    }
    assert_at_each_name("«§».greeting(\"Asha\")", &["t"], later);
}

#[test]
fn a_type_of_the_library_without_a_function_of_its_name_cant_be_called() {
    let of_type = |name: &str| T010::TypeForAValue { name }.into();
    let names = ["Instant", "List", "Request", "string"];
    assert_at_each_name("«§»", &names, of_type);
    assert_at_each_name("«§»()", &names, of_type);
    assert_at_each_name("«§»(5)", &["List", "Request", "string"], of_type);
}

/// Whichever name of the library it is, alone or called, none is a text.
#[test]
fn no_name_of_the_library_is_a_value_by_itself() {
    let without_an_error = |call: &str| {
        let names = StdId::all().map(StdId::name).filter(|name| {
            let text = format!("function void show() {{ string a = {name}{call} }}\n");
            let db = make_db(&[(TEST.path, &text)]);
            file_diags_rendered(&db, TEST.path).is_empty()
        });
        names.collect::<Vec<_>>()
    };
    assert_eq!(without_an_error(""), Vec::<&str>::new());
    assert_eq!(without_an_error("()"), NEVER_BACK);
}

#[test]
fn a_function_of_the_library_goes_where_one_of_its_type_does() {
    let run = |ty: &str, value: &str| {
        format!("function void run({ty} it) {{}}\nfunction void show() {{ run({value}) }}")
    };
    let right = [
        run("(Link) => void", "redirect"),
        run("() => void", "todo"),
        run("(string) => Regex", "regex"),
        run("(Duration) => void", "sleep"),
        // What each of these takes makes one.
        "function Url home() { return Url(\"https://example.com\") }".to_owned(),
        "function Instant start() { return Instant(\"2026-01-01T00:00:00Z\") }".to_owned(),
        "function Currency paid() { return Currency(Usd) }".to_owned(),
        "function HttpError same(HttpError e) { return HttpError(e) }".to_owned(),
        "function void show() { (Link) => void open = navigate; open(\"/\") }".to_owned(),
        // One of your own.
        "function string show(string t) { string a = t; return a }".to_owned(),
    ];
    assert_rows(
        SERVER,
        right.iter().map(|row| (row.as_str(), vec![])).collect(),
    );

    let (found, expected) = ("(string) => Regex", "(Link) => void");
    let wrong = run(expected, "«regex»");
    assert_rows(
        SERVER,
        vec![(&wrong, vec![T010::Mismatch { found, expected }.into()])],
    );
}
