//! `Plan::Free`, as Rust, C++ and PHP write it (Language specification → Lexical structure → Operators and
//! punctuation). Each `::` reads as the `.` it should be, in a value, a pattern and a type, and its error has a
//! quick fix behind the name of a type.

use laros_diagnostics::words::Place::Between;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, check, of_word};

/// The error that the line of the path `written` shows, which starts at byte `start`: at its first `::`.
fn no_colons(start: usize, written: &str) -> Diag {
    let first = start + written.find("::").expect("a joint");
    let error = of_word("::", Between, first..first + 2);
    if written.starts_with(char::is_uppercase) {
        error.not_safe(".")
    } else {
        error
    }
}

/// Places with `§` for a path, one or two of each kind.
const PLACES: [(Entry, &str); 8] = [
    (Entry::Body, "x = §\ny = 1\n"),
    (Entry::Body, "f(1, a: §(2).name)\ny = 1\n"),
    (Entry::Body, "if (a == §) { g() }\ny = 1\n"),
    // In Python, a path here is a slice.
    (Entry::Body, "x = xs[§]\ny = 1\n"),
    (Entry::Content, "<p title=\"@{§}\">@{a}</p>\n"),
    (Entry::Body, "List<§> x = a\ny = 1\n"),
    (
        Entry::Body,
        "match (a) {\n  §(n) => g(n)\n  _ => h()\n}\ny = 1\n",
    ),
    (Entry::File, "function void f(§ a) { }\nnumber b = 1\n"),
];

#[test]
fn a_path_joined_by_two_colons_is_one_error_and_reads_as_with_dots() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for path in ["Plan::Free", "ui::Todo", "std::ui::Todo"] {
            let laros = path.replace("::", ".");
            wrong.extend(differs(place, path, &laros, |start| no_colons(start, path)));
        }
    }
    assert_none(&wrong, PLACES.len() * 3);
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
