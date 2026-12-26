//! "A word that only stands before a value gives way to a name with a row on its line": `new Date()` is
//! about the `Date`, and `const [count, setCount] = useState(0)` is about the `useState`
//! (`docs/errors.md`, One error for a line).

use laros_diagnostics::{
    Diagnostic,
    words::{self, Place},
};

use crate::{Code, assert_shown_of, read, read_word};

/// Each of these words at its place, on a line with a `Date` behind it.
const LINES: [(Place, &str); 9] = [
    (Place::Statement, "«let» x = f(Date)\n"),
    (Place::Statement, "«var» x = f(Date)\n"),
    (Place::Statement, "«const» x = f(Date)\n"),
    (Place::Statement, "«val» x = f(Date)\n"),
    (Place::Statement, "«auto» x = f(Date)\n"),
    (Place::Before, "x = «new» Date()\n"),
    (Place::Behind, "f(x«!», Date)\n"),
    (Place::Behind, "f(x«!(»1), Date)\n"),
    (Place::Behind, "f(x«![»1], Date)\n"),
];

/// `marked` with its mark around `text` alone.
fn mark(text: &str, marked: &str) -> String {
    let marked = marked.replace(['«', '»'], "");
    let (before, after) = marked.split_once(text).expect("the text");
    format!("{before}«{text}»{after}")
}

/// Asserts that of `found` only the one at `shown` is shown, in whichever order they were found.
#[track_caller]
fn assert_only(shown: usize, found: Vec<(Diagnostic, String)>) {
    let shown = found[shown].clone();
    assert_shown_of(found, vec![shown]);
}

#[test]
fn a_word_before_a_value_gives_way_to_a_name_with_a_row_on_its_line() {
    for (place, line) in LINES {
        let name = read_word(Place::Name, &mark("Date", line));
        assert_only(1, vec![read_word(place, line), name]);
    }
    let hook = "«const» [count, setCount] = useState(0)\n";
    let name = read_word(Place::Name, &mark("useState", hook));
    assert_only(1, vec![read_word(Place::Statement, hook), name]);
    let call = "«const» xs = range(3)\n";
    let name = read_word(Place::CalledName, &mark("range", call));
    assert_only(1, vec![read_word(Place::Statement, call), name]);
}

/// `docs/errors.md` lists them. `!(` and `![` are the `!` behind a value too, where a bracket follows.
#[test]
fn no_other_word_gives_way() {
    let giving_way = words::all().filter(|(_, row)| row.yields);
    assert!(giving_way.clone().all(|(_, row)| row.others.is_none()));
    let mut found: Vec<&str> = giving_way.flat_map(|(_, row)| row.words).copied().collect();
    found.sort_unstable();
    let listed = ["!", "!(", "![", "auto", "const", "let", "new", "val", "var"];
    assert_eq!(found, listed);

    let typeof_a_date = "f(«typeof» Date)\n";
    let name = read_word(Place::Name, &mark("Date", typeof_a_date));
    assert_only(0, vec![read_word(Place::Before, typeof_a_date), name]);
    let compared = "f(a «===» Date)\n";
    let name = read_word(Place::Name, &mark("Date", compared));
    assert_only(0, vec![read((Code::S159, compared)), name]);
}

/// Not to a type with a row, a sign, a name that nothing declares or another word, and not to a name on
/// the next line.
#[test]
fn a_word_before_a_value_gives_way_to_nothing_else() {
    let line = "«const» x = f(nope === (HashMap m) => typeof m)\n";
    let found = vec![
        read_word(Place::Statement, line),
        read((Code::F007, &mark("nope", line))),
        read((Code::S159, &mark("===", line))),
        read_word(Place::Type, &mark("HashMap", line)),
        read_word(Place::Before, &mark("typeof", line)),
    ];
    assert_only(0, found);

    let lines = "«const» x = f(\n  Date)\n";
    let both = vec![
        read_word(Place::Statement, lines),
        read_word(Place::Name, &mark("Date", lines)),
    ];
    assert_shown_of(both.clone(), both);
}

#[test]
fn of_several_names_with_a_row_the_first_is_shown() {
    let line = "«const» x = f(Date, useState, new Foo())\n";
    let found = vec![
        read_word(Place::Statement, line),
        read_word(Place::Name, &mark("useState", line)),
        read_word(Place::Name, &mark("Date", line)),
        read_word(Place::Before, &mark("new", line)),
    ];
    assert_only(2, found);
}

/// "Of two about exactly the same text, the one whose word has a row comes first."
#[test]
fn of_two_errors_about_the_same_text_the_one_of_a_word_is_shown() {
    let line = "f(«typeof» a)\n";
    for other in [Code::S020, Code::F007] {
        assert_only(0, vec![read_word(Place::Before, line), read((other, line))]);
    }
}

/// Both rules at once: first the word stands for the other error about its text, then it gives way.
#[test]
fn a_word_gives_way_also_where_another_error_is_about_the_same_text() {
    for (place, line) in LINES {
        let date = mark("Date", line);
        let found = vec![
            read((Code::S020, line)),
            read_word(place, line),
            read((Code::S020, &date)),
            read_word(Place::Name, &date),
        ];
        assert_only(3, found);
    }
}

/// What's missing in front of `new`, and a longer error that starts there, come before the word. They
/// don't give way, so the name waits for the next run.
#[test]
fn an_error_that_comes_before_the_word_does_not_give_way() {
    let line = "f(a «new» Date())\n";
    for first in ["f(a «»new Date())\n", "f(a «new Date())\n»"] {
        let found = vec![
            read((Code::S020, first)),
            read_word(Place::Before, line),
            read_word(Place::Name, &mark("Date", line)),
        ];
        assert_only(0, found);
    }
}

/// "An error over several lines also stands for the errors inside it", so the name isn't there to give
/// way to.
#[test]
fn a_word_stays_where_another_error_stands_for_the_name() {
    let line = "«const» x = f(Date\n";
    let found = vec![
        read_word(Place::Statement, line),
        read((Code::S021, &mark("(Date\n", line))),
        read_word(Place::Name, &mark("Date", line)),
    ];
    assert_only(0, found);
}
