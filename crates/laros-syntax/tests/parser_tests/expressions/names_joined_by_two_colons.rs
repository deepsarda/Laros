//! `Plan::Free`, as Rust, C++ and PHP write it: "`Plan.Free`", and `std::string` is "`string`" (Language
//! specification → Lexical structure → Operators and punctuation). A path is one mistake however many
//! `::` it has, and it reads as it does with a `.` for each: in a value, a pattern and a type.

use laros_diagnostics::{NoteId, messages::S149};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The one error of the path `written` from byte `start`, at its first `::`. The names between the first
/// joint and the last are part of what the edit covers.
fn no_colons(start: usize, written: &str) -> Diag {
    let first = start + written.find("::").expect("a joint");
    let last = start + written.rfind("::").expect("a joint");
    let laros = written.replace("::", ".");
    let error = diag(
        S149 {
            word: "::",
            fix: NoteId::WriteInstead.with([&laros]),
        },
        first..first + 2,
        "::",
    );
    if first == last {
        return error.safe(".");
    }
    let edited = written[first - start..last + 2 - start].replace("::", ".");
    error.safe_over(first..last + 2, &edited)
}

/// The one error of `std::` at byte `start`, before the built-in type `ty`.
fn no_namespace(start: usize, namespace: &str, ty: &str) -> Diag {
    diag(
        S149 {
            word: namespace,
            fix: NoteId::WriteInstead.with([ty]),
        },
        start..start + namespace.len(),
        namespace,
    )
    .safe("")
}

/// Places of a value.
const VALUES: [(Entry, &str); 20] = [
    (Entry::Body, "x = §\ny = 1\n"),
    (Entry::Body, "Plan x = §\ny = 1\n"),
    (Entry::Body, "x = §(1)\ny = 1\n"),
    (Entry::Body, "x = §(1).name\ny = 1\n"),
    (Entry::Body, "x = §.name\ny = 1\n"),
    (Entry::Body, "x = §[0]\ny = 1\n"),
    (Entry::Body, "§(1)\ny = 1\n"),
    (Entry::Body, "a()\n§()\ny = 1\n"),
    (Entry::Body, "f(1, §)\ny = 1\n"),
    (Entry::Body, "f(a: §)\ny = 1\n"),
    (Entry::Body, "x = [§, 2]\ny = 1\n"),
    (Entry::Body, "x = Todo { a: § }\ny = 1\n"),
    (Entry::Body, "x = { \"a\": § }\ny = 1\n"),
    (Entry::Body, "x = -§ + b\ny = 1\n"),
    (Entry::Body, "if (a == §) { g() }\ny = 1\n"),
    (Entry::Body, "x = \"a @{§} b\"\ny = 1\n"),
    (Entry::Body, "x = if (a) § else b\ny = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Content, "<p>@{§}</p>\n"),
    (Entry::Content, "<A plan=@{§} />\n"),
];

/// Places of a type or a case, whose name starts uppercase.
const TYPES: [(Entry, &str); 13] = [
    (Entry::Body, "§ x = a\ny = 1\n"),
    (Entry::Body, "§? x = a\ny = 1\n"),
    (Entry::Body, "List<§> x = a\ny = 1\n"),
    (Entry::Body, "x = l.map((§ t) => t)\ny = 1\n"),
    (Entry::Body, "x = a is §\ny = 1\n"),
    (Entry::Body, "if (a is § && b) { g() }\ny = 1\n"),
    (
        Entry::Body,
        "match (a) {\n  § => g()\n  _ => h()\n}\ny = 1\n",
    ),
    (
        Entry::Body,
        "match (a) {\n  §(n) => g(n)\n  _ => h()\n}\ny = 1\n",
    ),
    (Entry::Body, "for (§ t of a) { g(t) }\ny = 1\n"),
    (Entry::File, "function § f(§ a) { return a }\n"),
    (Entry::File, "record R { § a }\n"),
    (Entry::File, "component C(§ a) {\n  <p>a</p>\n}\n"),
    (Entry::File, "§ a = b\n"),
];

#[test]
fn a_path_joined_by_two_colons_is_one_error_in_every_place_of_a_value() {
    let mut wrong = Vec::new();
    let paths = [
        "Plan::Free",
        "a::b",
        "Plan::from",
        "_a1::b2",
        "a::b::c",
        "std::math::Max::d",
    ];
    for place in VALUES {
        for path in paths {
            let laros = path.replace("::", ".");
            wrong.extend(differs(place, path, &laros, |start| no_colons(start, path)));
        }
    }
    assert_none(&wrong, VALUES.len() * paths.len());
}

/// Places inside an index.
const INDEXES: [(Entry, &str); 7] = [
    (Entry::Body, "x = xs[§]\ny = 1\n"),
    (Entry::Body, "x = f(xs[§].name, 1)\ny = 1\n"),
    (Entry::Body, "xs[§] = 1\ny = 1\n"),
    (Entry::Body, "x = xs[f(§)]\ny = 1\n"),
    (Entry::Body, "x = xs[n + ys[§]]\ny = 1\n"),
    (Entry::Body, "x = \"a @{xs[§]} b\"\ny = 1\n"),
    (Entry::Content, "<p>@{xs[§]}</p>\n"),
];

/// In Python, `xs[a::b]` takes every `b`th item from `a` on, and `xs[a.b]` would be other code that has no
/// error. So that's a guess, and "`laros fix` leaves it to you" (Statements → Statements of other
/// languages). No slice starts with a type.
#[test]
fn a_joint_in_an_index_has_an_edit_only_after_a_types_name() {
    let mut wrong = Vec::new();
    let paths = [
        ("a::b", false),
        ("_a1::b2", false),
        ("a::b::c", false),
        ("Plan::Free", true),
        ("Plan::from", true),
    ];
    for place in INDEXES {
        for (path, has_edit) in paths {
            let laros = path.replace("::", ".");
            wrong.extend(differs(place, path, &laros, |start| {
                let error = no_colons(start, path);
                if has_edit {
                    return error;
                }
                Diag {
                    safe: None,
                    over: None,
                    ..error
                }
            }));
        }
    }
    assert_none(&wrong, INDEXES.len() * paths.len());
}

/// Beside an index, or as the list that's looked into, it's no slice.
#[test]
fn a_joint_beside_an_index_keeps_its_edit() {
    let places = [
        (Entry::Body, "x = [§]\ny = 1\n"),
        (Entry::Body, "x = [xs[0], §]\ny = 1\n"),
        (Entry::Body, "x = xs[0] + §\ny = 1\n"),
        (Entry::Body, "x = §[n]\ny = 1\n"),
        (Entry::Body, "f(xs[n], §)\ny = 1\n"),
        (Entry::Content, "<p>@{xs[n]} @{§}</p>\n"),
    ];
    let mut wrong = Vec::new();
    for place in places {
        for path in ["a::b", "Plan::Free"] {
            let laros = path.replace("::", ".");
            wrong.extend(differs(place, path, &laros, |start| no_colons(start, path)));
        }
    }
    assert_none(&wrong, places.len() * 2);
}

#[test]
fn a_type_joined_by_two_colons_is_one_error_in_every_place_of_a_type() {
    let mut wrong = Vec::new();
    for (entry, place) in TYPES {
        // Where a place has two, the other is right.
        let first = place.find('§').expect("a type's place") + '§'.len_utf8();
        let place = place[..first].to_owned() + &place[first..].replace('§', "ui.Todo");
        wrong.extend(differs((entry, &place), "ui::Todo", "ui.Todo", |start| {
            no_colons(start, "ui::Todo")
        }));
    }
    assert_none(&wrong, TYPES.len());
}

/// C++ has its string in a namespace, and Laros has its own in none.
#[test]
fn a_namespace_before_a_built_in_type_is_one_error_whose_edit_leaves_it_out() {
    let mut wrong = Vec::new();
    let mut texts = 0;
    for (entry, place) in TYPES {
        // `string(n)` is no pattern, and `string` none alone.
        if place.contains("match") || place.matches('§').count() > 1 {
            continue;
        }
        for ty in ["string", "number", "boolean"] {
            for namespace in ["std::", "core::"] {
                texts += 1;
                let place = place.replace('§', &format!("§{ty}"));
                wrong.extend(differs((entry, &place), namespace, "", |start| {
                    no_namespace(start, namespace, ty)
                }));
            }
        }
    }
    assert_none(&wrong, texts);
}

#[test]
fn each_path_of_a_text_is_an_error_of_its_own() {
    let input = concat!(
        "x = [Plan::Free,\n",
        "  Plan::Pro]\n",
        "match (p) {\n",
        "  Plan::Free |\n",
        "    Plan::Pro =>\n",
        "    a::b::c(1)\n",
        "  Plan::Team(n) => n\n",
        "}\n",
        "List<std::string> l = []\n",
    );
    let path = |path: &str, nth: usize| no_colons(at(input, path, nth).start, path);
    assert_parse(
        "names_joined_by_two_colons",
        Entry::Body,
        input,
        &[
            path("Plan::Free", 0),
            path("Plan::Pro", 0),
            path("Plan::Free", 1),
            path("Plan::Pro", 1),
            path("a::b::c", 0),
            path("Plan::Team", 0),
            no_namespace(at(input, "std::", 0).start, "std::", "string"),
        ],
    );
}

/// Only code has paths: in text, in a string and in a stylesheet the colons are what's written.
#[test]
fn two_colons_outside_code_are_no_error() {
    let input = concat!(
        "<!-- Like Plan::Free. -->\n",
        "component C() {\n",
        "  <!-- Plan::Free -->\n",
        "  <p class=\"a::b\" title=\"Plan::Free\">Plan::Free std::string</p>\n",
        "  <p>@{\"Plan::Free\"}</p>\n",
        "  style {\n",
        "    p::before { color: red }\n",
        "    a:hover::after { color: red }\n",
        "  }\n",
        "}\n",
    );
    assert_parse("two_colons_outside_code", Entry::File, input, &[]);
}

/// One colon that touches both names joins nothing.
#[test]
fn a_single_colon_between_names_is_no_error() {
    let input = "x = Todo { a:b, c:d }\nf(a:b, c: d)\nx = { \"a\":b }\n";
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, []);
}
