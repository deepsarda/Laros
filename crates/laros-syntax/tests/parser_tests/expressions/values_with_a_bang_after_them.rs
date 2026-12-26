//! TypeScript's `u!`, for a value that isn't `null`. "There's no `undefined`, and no force-unwrap. Where
//! you know a value is there, `.orBug("reason")` says why" (Language specification → Types →
//! Nullable types, rule 4). So a `!` after a value is one error, and what stands around it is read as if the
//! value stood there alone. Before a value, a `!` is "not", and `a != b` compares.

use laros_diagnostics::words::Place::Behind;

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, of_word};

/// The error at the `bangs` behind `value`, which starts at `start`, with the text `behind` them: an index or
/// a call has a row of its own.
fn no_bang(start: usize, value: &str, bangs: &str, behind: &str) -> Diag {
    let word = match behind.chars().next() {
        Some('(') => "!(",
        Some('[') => "![",
        _ => "!",
    };
    let at = start + value.len();
    Diag {
        text: bangs.to_owned(),
        ..of_word(word, Behind, at..at + bangs.len())
    }
}

/// A value and its bangs, and what's written after them.
const FORMS: [(&str, &str, &str); 25] = [
    ("u", "!", ""),
    ("u", "!", ".length"),
    ("u", "!", "[0]"),
    ("u", "!", "(a)"),
    ("u", "!!", ""),
    ("u", "!!", ".length"),
    ("u", "!", ".f(a).g"),
    ("u", "!", "?.v"),
    ("u.v", "!", ""),
    ("u.v", "!", ".w"),
    ("u.v", "!", "[0].w"),
    ("u", "!", " + 1"),
    ("u", "!", " == b"),
    // What no test narrows.
    ("f(a)", "!", ""),
    ("u[0]", "!", ""),
    ("u.f()", "!", ""),
    ("f(a).v", "!", ""),
    // A chain that may end early.
    ("u?.v", "!", ""),
    ("u?.v.w", "!", ""),
    ("u?.f()", "!", ""),
    ("u?.v[0]", "!", ""),
    // What's never `null`, and `null` itself.
    ("null", "!", ""),
    ("1", "!", ""),
    ("5s", "!", ""),
    ("true", "!", ""),
];

#[test]
fn a_bang_after_a_value_is_one_error_in_every_place_of_a_value() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (value, bangs, after) in FORMS {
            let written = format!("{value}{bangs}{after}");
            let right = format!("{value}{after}");
            wrong.extend(differs(place, &written, &right, |start| {
                no_bang(start, value, bangs, after)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * FORMS.len());
}

/// The same after an operator, a comma or a `!`, and with more behind the value.
#[test]
fn a_bang_after_a_value_beside_others_is_one_error() {
    let mut wrong = Vec::new();
    let places = [
        "x = a + §\nz = 1\n",
        "x = a && §\nz = 1\n",
        "x = !§\nz = 1\n",
        "x = a != §\nz = 1\n",
        "x = §?.w ?? a\nz = 1\n",
        "g(a, §)\nz = 1\n",
        "g(§.v, a)\nz = 1\n",
        "x = [§, a]\nz = 1\n",
        "return §\n",
    ];
    for place in places {
        let behind = &place[place.find('§').expect("a place") + '§'.len_utf8()..];
        let expected = |start| no_bang(start, "u", "!", behind);
        wrong.extend(differs((Entry::Body, place), "u!", "u", expected));
    }
    assert_none(&wrong, places.len());
}

#[test]
fn the_tree_of_values_with_a_bang_after_them() {
    let input = concat!(
        "x = a!.length\n",
        "g(b!)\n",
        "x = c!\n",
        "x = d![0]\n",
        "x = e!!\n",
        "if (h!.ok) {\n  g(k.l!) }\n",
        "x = [m!, 1]\n",
        "y = 2\n",
    );
    let error = |value: &str, bangs: &str| {
        let all = at(input, &format!("{value}{bangs}"), 0);
        no_bang(all.start, value, bangs, &input[all.end..])
    };
    assert_parse(
        "values_with_a_bang_after_them",
        Entry::Body,
        input,
        &[
            error("a", "!"),
            error("b", "!"),
            error("c", "!"),
            error("d", "!"),
            error("e", "!!"),
            error("h", "!"),
            error("k.l", "!"),
            error("m", "!"),
        ],
    );
}

#[test]
fn the_tree_of_values_with_a_bang_after_them_in_markups_code() {
    let input = concat!(
        "<p class=@{a!}\n",
        "  title=\"b! @{c!.d}\">\n",
        "  @{e!}! f!.g</p>\n",
        "@if (h!) { <b>x</b> }\n",
    );
    let error = |value: &str, written: &str| {
        no_bang(at(input, written, 0).start, value, "!", &written[2..])
    };
    assert_parse(
        "values_with_a_bang_after_them_in_markup",
        Entry::Content,
        input,
        &[
            error("a", "a!}"),
            error("c", "c!.d"),
            error("e", "e!}"),
            error("h", "h!)"),
        ],
    );
}

/// What's assigned to is set whether it was `null` or not.
#[test]
fn a_bang_in_what_is_assigned_to_is_one_error() {
    let mut wrong = Vec::new();
    let targets = [
        ("u", ".v"),
        ("u", "[0]"),
        ("u", ".v.w"),
        ("u", ""),
        ("u.v", ""),
        ("u[0]", ""),
    ];
    let places = [
        "§ = 1\nz = 1\n",
        "§ += 1\nz = 1\n",
        "g(() => { § = 1 })\nz = 1\n",
    ];
    for place in places {
        for (value, after) in targets {
            let (written, right) = (format!("{value}!{after}"), format!("{value}{after}"));
            wrong.extend(differs((Entry::Body, place), &written, &right, |start| {
                no_bang(start, value, "!", after)
            }));
        }
    }
    assert_none(&wrong, places.len() * targets.len());
}

/// The second shows on another line than the first.
#[test]
fn each_bang_of_a_chain_is_an_error() {
    let input = "x = a!.b!.c\nx = a!\n  .b!.c\ny = 2\n";
    let bang = |nth| of_word("!", Behind, at(input, "!", nth));
    let checked = check(Entry::Body, input);
    assert_eq!(checked.found, [bang(0), bang(1), bang(2), bang(3)]);
    assert_eq!(checked.diags, [bang(0), bang(2), bang(3)]);
}

/// A `!` before a value, the operator `!=`, the start of the next line's statement, and any `!` in a
/// text.
#[test]
fn a_bang_before_a_value_and_one_in_a_text_are_no_error() {
    let input = concat!(
        "x = a != b\n",
        "x = a!=b\n",
        "x = a!=!b\n",
        "x = !u\n",
        "x = !!u\n",
        "x = !u.v\n",
        "x = a && !b\n",
        "if (!u) { g(!u, a != b) }\n",
        "x = u\n",
        "!b\n",
        "x = \"@{u}! u!.v\"\n",
        "<p title=\"@{u}! u!\">Hi @{u}! u!.v u![0]</p>\n",
    );
    let checked = assert_parse("bangs_before_values_and_in_texts", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 12);
}
