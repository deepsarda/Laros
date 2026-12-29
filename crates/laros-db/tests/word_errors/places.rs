//! "A row is tested in every place, not only with its examples …. Each gives exactly one error"
//! (`docs/errors.md`, How a message is tested). Each word of the table stands here in each place where
//! code, a type or a tag of its kind can stand, and the one error is always its row's, at the word.

use std::ops::Range;

use laros_diagnostics::words::{Place, QuickFix, RowId, Topic, row};

use super::{
    File, Found, Wrong, assert_all, error_of_row, undeclared, undeclared_near, unmarked,
    without_fix, words_at,
};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// Where a value stands, with `§` for it.
pub(super) const VALUES: [File<'_>; 31] = [
    // A statement by itself, and what stands in one.
    (LR, "function void go() { § }\n"),
    (
        LR,
        "function void go() {\n  number a = 1\n  §\n  log.info(a)\n}\n",
    ),
    (LR, "function void go() { number a = § }\n"),
    (LR, "function void go() {\n  mut number a = 1\n  a = §\n}\n"),
    (
        LR,
        "function void go() {\n  mut number a = 1\n  a += §\n}\n",
    ),
    (LR, "function number go() { return § }\n"),
    (
        LR,
        "function void go() { for (number n of §) { log.info(n) } }\n",
    ),
    // In an expression, a call, a list, a map, a record and a string.
    (LR, "function void go() { number a = 1 + § * 2 }\n"),
    (LR, "function void go() { log.info(§) }\n"),
    (LR, "function void go() { log.info(\"a\", b: §) }\n"),
    (LR, "function void go() { log.info([1, §, 2]) }\n"),
    (
        LR,
        "function void go() { Map<string, number> m = { \"a\": § } }\n",
    ),
    (
        LR,
        "record R { number n }\nfunction R go() { return R { n: § } }\n",
    ),
    (LR, "function void go() { log.info(\"a @{§} b\") }\n"),
    // In a condition.
    (LR, "function void go() { if (§ != 1) { return } }\n"),
    (
        LR,
        "function void go() { while (1 == 2 || § == 1) { return } }\n",
    ),
    (LR, "function number go() { return if (§ == 1) 2 else 3 }\n"),
    (
        LR,
        "function number go(number a) { return match (a) { 1 => §; _ => 2 } }\n",
    ),
    // In a lambda, and in a function of a function.
    (
        LR,
        "function void go(List<number> l) { l.map((number n) => §) }\n",
    ),
    (
        LR,
        "function void go(List<number> l) { l.forEach((number n) => { log.info(§) }) }\n",
    ),
    (
        LR,
        "function void go() {\n  function void inner() { log.info(§) }\n  inner()\n}\n",
    ),
    // At the top of a file, and as a default.
    (LR, "number a = §\n"),
    (LR, "function void go(number a = §) { log.info(a) }\n"),
    (LR, "record R { number a = § }\n"),
    ("lib/a.test.lr", "test \"a\" { assert § == 1 }\n"),
    ("lib/a.store.lr", "store S { mut number n = § }\n"),
    // In a component: state, an `@{ }` in text and in an attribute, a handler and a choice.
    (
        COMPONENT,
        "component C() {\n  mut number n = §\n  <p>@{n}</p>\n}\n",
    ),
    (COMPONENT, "component C() { <p>a @{§} b</p> }\n"),
    (COMPONENT, "component C() { <p title=@{§}>a</p> }\n"),
    (
        COMPONENT,
        "component C() { <button on:click=@{() => §}>a</button> }\n",
    ),
    (
        COMPONENT,
        "component C() { <div>@if (§ == 1) { <p>a</p> }</div> }\n",
    ),
];

/// How a program uses a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Use {
    /// By itself.
    Alone,
    Called,
    /// Before a `.`, and before one whose member is called.
    BeforeMember,
    BeforeMethod,
}

const USES: [(Use, &str); 4] = [
    (Use::Alone, "«§»"),
    (Use::Called, "«§»(1)"),
    (Use::BeforeMember, "«§».size"),
    (Use::BeforeMethod, "«§».go(1)"),
];

/// `place`, a file with a `§`, with `code` there, whose `«…»` is what the error marks.
fn program(place: &str, code: &str) -> (String, Range<usize>) {
    let (text, marks) = unmarked(&place.replace('§', code));
    let [mark] = &marks[..] else {
        panic!("one mark is wanted: {text}");
    };
    (text, mark.clone())
}

/// Checks that `word` in `code` at each of `places` is the one error of `row`, but where `instead` has
/// what's expected there.
fn check_in(
    wrong: &mut Wrong,
    places: &[File<'_>],
    code: &str,
    (row, word): (RowId, &str),
    instead: impl Fn(&str, Range<usize>) -> Option<Vec<Found>>,
) {
    for &(path, place) in places {
        let (text, mark) = program(place, &code.replace('§', word));
        let expected = instead(path, mark.clone())
            .unwrap_or_else(|| vec![error_of_row(row, word, &text, mark)]);
        // What the words with a quick fix of their own get is in `quick_fixes.rs`.
        if row.row().quick_fix == QuickFix::Own {
            let found = super::errors_of(&[(path, &text)]);
            let [error] = &found[..] else {
                wrong.check(&[(path, &text)], &expected);
                continue;
            };
            let expected = expected.into_iter().map(|e| Found {
                fixed: error.fixed.clone(),
                ..e
            });
            wrong.check(&[(path, &text)], &expected.collect::<Vec<_>>());
        } else if word.starts_with('$') {
            // The name behind the `$` is looked up too, but people see one error for a line.
            wrong.check_shown((path, &text), &expected);
        } else {
            wrong.check(&[(path, &text)], &expected);
        }
    }
}

/// A name of JavaScript, of React or of another language, wherever a value goes and whatever stands
/// behind it.
#[test]
fn a_name_has_the_error_of_its_row_wherever_a_value_stands() {
    assert_all(|wrong| {
        for (id, _, word) in words_at(Place::Name) {
            for (how, code) in USES {
                check_in(wrong, &VALUES, code, (id, word), |path, mark| {
                    match (word, how) {
                        // Each is a case of one of Laros's own unions: `logLevel: Error`.
                        ("Error" | "Symbol", Use::Alone) => Some(vec![]),
                        // By itself, or called, it may be a case of a union of the program's.
                        ("None" | "React", Use::Alone | Use::Called) => Some(vec![]),
                        // Only a component has the parameters that React's `props` holds.
                        ("props", _) if path != COMPONENT => Some(vec![undeclared(word, mark)]),
                        _ => None,
                    }
                });
            }
        }
    });
}

/// What the library has that's called almost like `word`: the translations and a module.
fn near(word: &str) -> Option<&'static str> {
    match word {
        "it" => Some("t"),
        "test" => Some("text"),
        _ => None,
    }
}

/// `items.forEach(len)`: by itself, a word that's only a function's name is a variable that nobody
/// declared, and what to write for the call would point away from that.
#[test]
fn a_functions_name_has_the_error_of_its_row_only_where_its_called() {
    assert_all(|wrong| {
        for place in [Place::CalledName, Place::CalledWord] {
            for (id, _, word) in words_at(place) {
                for (how, code) in USES {
                    if how == Use::Called {
                        check_in(wrong, &VALUES, code, (id, word), |_, _| None);
                        continue;
                    }
                    for (path, place) in VALUES {
                        let (text, mark) = program(place, &code.replace('§', word));
                        let expected = match near(word) {
                            // This one is a word of Laros's own, and right without the call.
                            _ if word == "notFound" => vec![],
                            Some(near) => vec![undeclared_near(near, word, &text, mark)],
                            None => vec![undeclared(word, mark)],
                        };
                        wrong.check(&[(path, &text)], &expected);
                    }
                }
            }
        }
    });
}

/// `React.useState` has the error of `useState`, with the name as it's written, over both parts. So has
/// each name that's React's own.
#[test]
fn a_name_after_react_has_the_error_of_its_row_over_both_parts() {
    assert_all(|wrong| {
        for (id, row, word) in words_at(Place::Name).chain(words_at(Place::CalledName)) {
            let is_reacts =
                word.starts_with("use") || matches!(word, "createContext" | "forwardRef" | "memo");
            if !is_reacts {
                continue;
            }
            assert_eq!(row.quick_fix, QuickFix::No, "{word}");
            let written = format!("React.{word}");
            for code in ["«§»", "«§»(1)", "«§».size", "«§»<number>(1)"] {
                check_in(wrong, &VALUES, code, (id, &written), |_, _| None);
            }
        }
    });
}

/// The names with a row that the browser has, so that they're right behind a `dom.`.
const OF_THE_BROWSER: [&str; 11] = [
    "addEventListener",
    "alert",
    "confirm",
    "document",
    "history",
    "location",
    "navigator",
    "print",
    "prompt",
    "removeEventListener",
    "window",
];

/// "The browser's own objects don't have them either …, so `dom.window.fetch(...)` gets the same error
/// as the bare form" (Language specification → Modules → Replaced JavaScript built-ins, rule 3). There's
/// no quick fix, since what goes in the place of the name takes the `dom.` with it.
#[test]
fn a_name_behind_dom_has_the_error_of_its_row_without_a_quick_fix() {
    assert_all(|wrong| {
        for (id, _, word) in words_at(Place::Name) {
            // What a dotted word is part of comes first: the `JSON` of `dom.JSON.parse`. `None` may be a
            // case of a union.
            if word.contains('.') || word == "None" {
                continue;
            }
            for code in [
                "dom.«§»",
                "dom.«§»(1)",
                "dom.window.«§»(1)",
                "dom.window.window.«§».size",
            ] {
                check_in(wrong, &VALUES[8..9], code, (id, word), |_, mark| {
                    Some(if OF_THE_BROWSER.contains(&word) {
                        vec![]
                    } else {
                        vec![without_fix(id, word, mark)]
                    })
                });
            }
        }
    });
}

/// `f"hi"`, in every place where a string stands.
#[test]
fn a_tag_before_a_string_has_the_error_of_its_row() {
    assert_all(|wrong| {
        for (id, _, word) in words_at(Place::Tag) {
            for code in ["«§»\"hi\"", "«§»\"hi {name}\"", "«§»\"hi\".length"] {
                check_in(wrong, &VALUES, code, (id, word), |_, _| None);
            }
            // Without the string it's a name like any other.
            for (_, code) in USES {
                check_in(wrong, &VALUES, code, (id, word), |_, mark| {
                    Some(vec![undeclared(word, mark)])
                });
            }
        }
    });
}

/// `pass`, which Python writes alone in a block.
#[test]
fn a_word_alone_on_its_line_has_the_error_of_its_row_only_there() {
    let mut alone: Vec<File<'_>> = vec![
        (LR, "function void go() { § }\n"),
        (LR, "function void go() {\n  §\n}\n"),
        (
            LR,
            "function void go() {\n  number a = 1\n  §\n  log.info(a)\n}\n",
        ),
        (LR, "function void go() {\n  if (1 == 1) {\n    §\n  }\n}\n"),
        (
            LR,
            "function void go() { if (1 == 1) { log.info(1) } else { § } }\n",
        ),
        (LR, "function void go() { while (1 == 1) { § } }\n"),
        (
            LR,
            "function void go(List<number> l) { l.forEach((number n) => { log.info(n); § }) }\n",
        ),
        (
            LR,
            "function void go(List<number> l) { l.forEach((number n) => { § }) }\n",
        ),
        ("lib/a.test.lr", "test \"a\" { § }\n"),
        (
            COMPONENT,
            "component C() {\n  effect { § }\n  <p>a</p>\n}\n",
        ),
    ];
    // The first two are statements by themselves. All that an arm or a lambda does stands alone too.
    let (does_nothing_else, values): (Vec<File<'_>>, Vec<File<'_>>) = VALUES[2..]
        .iter()
        .partition(|(_, place)| place.contains("=> §"));
    alone.extend(does_nothing_else);
    assert_all(|wrong| {
        for (id, _, word) in words_at(Place::Line) {
            check_in(wrong, &alone, "«§»", (id, word), |_, _| None);
            check_in(wrong, &values, "«§»", (id, word), |_, mark| {
                Some(vec![undeclared(word, mark)])
            });
            for (_, code) in &USES[1..] {
                check_in(wrong, &VALUES, code, (id, word), |_, mark| {
                    Some(vec![undeclared(word, mark)])
                });
            }
        }
    });
}

/// `x is undefined`, in every place where a test stands.
#[test]
fn a_word_behind_is_has_the_error_of_its_row() {
    let tested =
        "record P { string? nick }\nfunction string? first(List<string> l) { return l[0] }\n";
    assert_all(|wrong| {
        for (id, _, word) in words_at(Place::BehindIs) {
            // The parser finds a text and `null` there. `None` may be a case of a union.
            if matches!(word, "\"…\"" | "null" | "None") {
                continue;
            }
            for (path, place) in VALUES {
                // `x` is declared in each file, as a constant beside what's there.
                let place = format!("{tested}string? x = null\n{place}");
                for code in [
                    "(x is «§»)",
                    "(first([]) is «§»)",
                    "(x is «§» || x == \"a\")",
                ] {
                    check_in(wrong, &[(path, &place)], code, (id, word), |_, _| None);
                }
            }
        }
    });
}

/// `<Fragment>`, wherever a tag stands. The error marks the name in the opening tag, as every one about an
/// element's name does.
#[test]
fn an_element_has_the_error_of_its_row_wherever_a_tag_stands() {
    let tags: [File<'_>; 7] = [
        (COMPONENT, "component C() { § }\n"),
        (
            COMPONENT,
            "component C() {\n  <p>a</p>\n  §\n  <p>b</p>\n}\n",
        ),
        (COMPONENT, "component C() { <main>a § b</main> }\n"),
        (
            COMPONENT,
            "component C() { <main>@if (1 == 1) { § }</main> }\n",
        ),
        (
            COMPONENT,
            "component C(List<string> l) { <main>@for (string s of l; key s) { § }</main> }\n",
        ),
        (
            COMPONENT,
            "component C() { <main>@match (1) { 1 => §; _ => <p>a</p> }</main> }\n",
        ),
        ("routes/page.lr", "page P() { <main>§</main> }\n"),
    ];
    assert_all(|wrong| {
        for (id, _, word) in words_at(Place::Element) {
            for code in [
                "<«§»><p>a</p></§>",
                "<«§» />",
                "<«§»></§>",
                "<«§» title=\"a\">a <b>c</b></§>",
            ] {
                check_in(wrong, &tags, code, (id, word), |_, _| None);
            }
        }
    });
}

/// Where a type stands, with `§` for it.
const TYPES: [File<'_>; 23] = [
    (LR, "function void go(§ a) { log.info(a) }\n"),
    (LR, "function void go(number a, § b) { log.info(a, b) }\n"),
    (LR, "function void go(§? a) { log.info(a) }\n"),
    (LR, "function § go() { return go() }\n"),
    (LR, "function List<§> go() { return go() }\n"),
    (LR, "function void go(Map<string, §> a) { log.info(a) }\n"),
    (
        LR,
        "function void go(Result<§, string> a) { log.info(a) }\n",
    ),
    (LR, "function void go((§) => string a) { log.info(a) }\n"),
    (LR, "function void go((string) => § a) { log.info(a) }\n"),
    (
        LR,
        "function void go(number n) {\n  § a = go(n)\n  log.info(a)\n}\n",
    ),
    (
        LR,
        "function void go(number n) {\n  mut § a = go(n)\n  log.info(a)\n}\n",
    ),
    (
        LR,
        "function void go(List<string> l) { for (§ a of l) { log.info(a) } }\n",
    ),
    (
        LR,
        "function void go(List<string> l) { l.forEach((§ a) => log.info(a)) }\n",
    ),
    (
        LR,
        "function void go(string text) { log.info(json.parse<§>(text)) }\n",
    ),
    (LR, "record R { § a }\n"),
    (LR, "record R { string s; List<§>? a }\n"),
    (LR, "union U = A(§ a) | B\n"),
    (LR, "newtype N(§)\n"),
    (LR, "interface I { function § go(string a) }\n"),
    (
        LR,
        "record R { string s }\nimpl R { function void go(§ a) { log.info(a) } }\n",
    ),
    ("lib/a.store.lr", "store S { mut §? a = null }\n"),
    (COMPONENT, "component C(§ a) { <p>@{a}</p> }\n"),
    (
        COMPONENT,
        "component C() {\n  mut §? a = null\n  <p>@{a}</p>\n}\n",
    ),
];

/// What's written behind `word`, a type's name. A program may well call a type of its own `Record`, and only
/// miss its import, so such a name has the error of its row only with type arguments.
pub(super) fn type_args_behind(word: &str) -> &'static str {
    match word {
        "Dict" | "Dictionary" | "Record" => "<string, number>",
        "Dispatch" | "Omit" | "Option" | "Optional" | "Partial" | "Pick" | "Readonly" | "Vec" => {
            "<string>"
        }
        _ => "",
    }
}

/// The places of [`TYPES`] where `word` is read as a type, and is wrong as one. An interface's functions
/// may write `Self`. A `nil` where a statement starts, and in a call's `< >`, is read as the value that it
/// is in other languages.
fn places_of_type(word: &str) -> Vec<File<'static>> {
    let is_wrong = |&(_, place): &File<'_>| match word {
        "Self" => !place.starts_with("interface"),
        "nil" | "undefined" => {
            let of_code = ["  § a = ", "mut §", "parse<§>"];
            !of_code.iter().any(|code| place.contains(code))
        }
        _ => true,
    };
    TYPES.into_iter().filter(is_wrong).collect()
}

#[test]
fn a_type_has_the_error_of_its_row_wherever_a_type_stands() {
    assert_all(|wrong| {
        for (id, _, word) in words_at(Place::Type) {
            let code = format!("«§»{}", type_args_behind(word));
            check_in(wrong, &places_of_type(word), &code, (id, word), |_, _| None);
        }
    });
}

/// The browser's types are reached through `dom`. It has none of JavaScript's, so `dom.Date` gets the same
/// error as `Date`.
#[test]
fn a_type_behind_dom_has_the_error_of_its_row_without_a_quick_fix() {
    let is_a_global =
        |word: &str| row(word, Place::Name).is_some_and(|row| row.row().topic != Topic::Browser);
    let words: Vec<_> = words_at(Place::Type)
        .filter(|(.., word)| is_a_global(word))
        .collect();
    assert!(words.len() > 20, "{} types", words.len());
    assert_all(|wrong| {
        for (id, _, word) in words {
            for (path, place) in places_of_type(word) {
                let (text, mark) = program(place, &format!("dom.«{word}»"));
                let expected = without_fix(id, word, mark);
                wrong.check(&[(path, &text)], &[expected]);
            }
        }
    });
}

/// "A row is right in every place where it's shown, or it isn't one row": a word that's a type and a
/// value has one row for each, and neither is shown in the place of the other.
#[test]
fn a_word_with_two_places_has_the_row_of_the_place_where_it_stands() {
    let both: Vec<&str> = words_at(Place::Type)
        .map(|(.., word)| word)
        .filter(|word| row(word, Place::Name).is_some())
        .collect();
    assert!(both.len() > 15, "{both:?}");
    assert_all(|wrong| {
        for word in both {
            let [ty, value] =
                [Place::Type, Place::Name].map(|place| row(word, place).expect("a row"));
            let (text, marks) = unmarked(&format!(
                "function void go(«{word}» a) {{ log.info(a, «{word}».size) }}\n"
            ));
            let [at_type, at_value] = [0, 1].map(|n| marks[n].clone());
            let expected = [
                error_of_row(ty, word, &text, at_type),
                error_of_row(value, word, &text, at_value),
            ];
            wrong.check(&[(LR, &text)], &expected);
        }
    });
}
