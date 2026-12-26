//! A line that breaks off is one error, right behind its last token, whatever comes next: the next
//! statement, an empty line, a comment, the end of its block or the end of the file. "Something missing
//! is marked right behind the last token before it, on that token's line" (docs/errors.md → What an error
//! looks like), and "a declaration below an unfinished one is kept whole" (Compiler → 10. The front end →
//! The parser → Recovery, item 3).

use laros_diagnostics::{Message, messages::S178};

use super::said;
use super::said::Place::After;
use super::{Fix, assert_all_right, unmark, wrong_errors};
use crate::reads_as::outline;
use crate::{Entry, check};

/// A line with something missing at its end: the line, what its error says, and the line once `laros fix`
/// is done.
type Piece = (&'static str, Message, Fix<'static>);

/// Lines of a body that lack a value, a type or a name.
fn lines_that_lack_something() -> Vec<Piece> {
    vec![
        ("x =«»", said::value("="), Fix::No),
        ("x +=«»", said::value("+="), Fix::No),
        ("number x =«»", said::value("="), Fix::No),
        ("mut List<number> x =«»", said::value("="), Fix::No),
        ("derived number x =«»", said::value("="), Fix::No),
        ("x = a +«»", said::value("+"), Fix::To("x = a")),
        ("x = a * b -«»", said::value("-"), Fix::To("x = a * b")),
        ("x = f(a) &&«»", said::value("&&"), Fix::To("x = f(a)")),
        ("x = a ||«»", said::value("||"), Fix::To("x = a")),
        ("x = a ??«»", said::value("??"), Fix::To("x = a")),
        ("x = a ==«»", said::value("=="), Fix::To("x = a")),
        ("return a <=«»", said::value("<="), Fix::To("return a")),
        ("x = \"a\" +«»", said::value("+"), Fix::To("x = \"a\"")),
        ("x = !«»", said::value("!"), Fix::No),
        ("x = a + -«»", said::value("-"), Fix::No),
        ("x = await«»", said::value("await"), Fix::No),
        ("x = () =>«»", said::value("=>"), Fix::No),
        ("x = (number n) =>«»", said::value("=>"), Fix::No),
        ("x = if (a) 1 else«»", said::value("else"), Fix::No),
        ("x = a is«»", said::a_type("is"), Fix::To("x = a")),
        ("mut number«»", said::only_a_type("variable"), Fix::No),
        ("List<string>«»", said::only_a_type("variable"), Fix::No),
    ]
}

/// Lines of a body that end in a dot.
fn lines_that_end_in_a_dot() -> Vec<Piece> {
    let value = "this value";
    vec![
        ("x = a.«»", said::after_a_dot("`a`"), Fix::To("x = a")),
        ("x = a.b.«»", said::after_a_dot("`b`"), Fix::To("x = a.b")),
        ("a.b.«»", said::after_a_dot("`b`"), Fix::To("a.b")),
        ("return a.«»", said::after_a_dot("`a`"), Fix::To("return a")),
        ("x = a?.«»", said::after_a_dot("`a`"), Fix::To("x = a")),
        ("f(a).«»", said::after_a_dot(value), Fix::To("f(a)")),
        ("x = l[0].«»", said::after_a_dot(value), Fix::To("x = l[0]")),
        (
            "x = \"a\".«»",
            said::after_a_dot(value),
            Fix::To("x = \"a\""),
        ),
    ]
}

/// Lines of a body with an open bracket, whose other half belongs at the line's end.
fn lines_with_an_open_bracket() -> Vec<Piece> {
    let open = said::never_closed;
    vec![
        ("f«(»", open("("), Fix::To("f()")),
        ("f«(»a", open("("), Fix::To("f(a)")),
        ("f«(»a,", open("("), Fix::To("f(a,)")),
        ("f«(»a, b: 1", open("("), Fix::To("f(a, b: 1)")),
        ("x = f«(»1, g(a)", open("("), Fix::To("x = f(1, g(a))")),
        ("x = f(g(a)).h«(»b", open("("), Fix::To("x = f(g(a)).h(b)")),
        ("x = «(»a + b", open("("), Fix::To("x = (a + b)")),
        ("x = «[»", open("["), Fix::To("x = []")),
        ("x = «[»1, 2", open("["), Fix::To("x = [1, 2]")),
        ("x = «[»\"a\",", open("["), Fix::To("x = [\"a\",]")),
        ("x = a«[»0", open("["), Fix::To("x = a[0]")),
    ]
}

/// Lines of a body with the open brace of a map or a record's fields. The next `}` on their line closes it.
fn lines_with_an_open_brace() -> Vec<Piece> {
    let open = || said::never_closed("{");
    vec![
        ("x = «{» \"a\": 1", open(), Fix::To("x = { \"a\": 1 }")),
        ("x = Todo «{» a: 1", open(), Fix::To("x = Todo { a: 1 }")),
    ]
}

/// Every line of a body that breaks off.
fn lines_of_a_body() -> Vec<Piece> {
    [
        lines_that_lack_something(),
        lines_that_end_in_a_dot(),
        lines_with_an_open_bracket(),
        lines_with_an_open_brace(),
    ]
    .concat()
}

/// Lines of a file that break off.
fn lines_of_a_file() -> Vec<Piece> {
    vec![
        ("number x =«»", said::value("="), Fix::No),
        (
            "export number x = 1 +«»",
            said::value("+"),
            Fix::To("export number x = 1"),
        ),
        (
            "number x = a.«»",
            said::after_a_dot("`a`"),
            Fix::To("number x = a"),
        ),
        (
            "number x = f«(»a",
            said::never_closed("("),
            Fix::To("number x = f(a)"),
        ),
        ("union U =«»", said::a_case("="), Fix::No),
        ("union U = A |«»", said::a_case("|"), Fix::To("union U = A")),
        (
            "record«»",
            said::no_name("record", "record Todo { string title }"),
            Fix::No,
        ),
        (
            "function void«»",
            said::no_name("function", "function void save()"),
            Fix::No,
        ),
        (
            "function«»",
            said::no_name("function", "function void save()"),
            Fix::No,
        ),
        (
            "component«»",
            said::no_name("component", "component Card()"),
            Fix::No,
        ),
        ("record R«»", said::a_bracket("{", After("R")), Fix::No),
        (
            "function void f«»",
            said::a_bracket("(", After("f")),
            Fix::No,
        ),
        ("component C«»", said::a_bracket("(", After("C")), Fix::No),
        // Its agreed text is about the whole of it, so that's what it marks.
        ("«newtype Id»", S178::Parentheses {}.into(), Fix::No),
        ("import { a }«»", said::no_path(), Fix::No),
        ("import a«»", said::no_path(), Fix::No),
        ("import { a } from«»", said::no_path(), Fix::No),
    ]
}

/// What stands behind the line, with `§` for the line below.
const THE_LINE_BELOW: [&str; 10] = [
    "\n§",
    "   \n§",
    "\n\n§",
    "\n   \n\n\n§",
    "\r\n§",
    "\r\n\r\n§",
    " <!-- a note -->\n§",
    "<!-- a note -->\n§",
    "\n<!-- a note -->\n§",
    " <!-- a note\nover two lines -->\n§",
];

const THE_END_OF_THE_FILE: [&str; 8] = [
    "",
    "   ",
    "\n",
    "\n\n  \n",
    "\r\n",
    " <!-- a note -->",
    "<!-- a note -->\n",
    "\n<!-- a note -->\n",
];

/// The end of a block around the line: what stands before the line, and behind it.
const THE_END_OF_ITS_BLOCK: [[&str; 2]; 3] = [
    ["if (done) {\n  ", "\n}\n§"],
    ["if (done) {\n  ", " <!-- a note -->\n\n}\n§"],
    ["save = () => {\n  first()\n  ", "\n}\n§"],
];

/// The same on the line itself, where a `;` ends the line too.
const AN_END_ON_THE_LINE: [[&str; 2]; 3] = [
    ["if (done) { ", " }\n§"],
    ["", "; §"],
    ["", " ; <!-- a note -->\n§"],
];

const STATEMENT: &str = "number below = 2\n";
const DECLARATION: &str = "record Below { string s }\n";

/// What's wrong with `piece` where `before` and `behind` stand around it, if anything. `below` stands at
/// the `§`, and has to be read as it is alone.
#[track_caller]
fn wrong_between(
    entry: Entry,
    (line, says, fix): &Piece,
    [before, behind]: [&str; 2],
    below: &str,
) -> Option<String> {
    let put = |line: &str| format!("{before}{line}{}", behind.replace('§', below));
    let marked = put(line);
    let found = match fix {
        Fix::No | Fix::Any => wrong_errors(entry, &marked, says, *fix),
        Fix::To(fixed) => wrong_errors(entry, &marked, says, Fix::To(&put(fixed))),
    };
    if found.is_some() || !behind.contains('§') {
        return found;
    }
    let alone = check(entry, below);
    assert_eq!(alone.diags, [], "{below:?}");
    let whole = alone.root().first_child().map(|node| outline(&node));
    let last = check(entry, &unmark(&marked).0).root().last_child();
    (last.map(|node| outline(&node)) != whole)
        .then(|| format!("{marked:?}: {below:?} isn't read as it is alone"))
}

#[test]
fn a_line_that_breaks_off_is_one_error_at_its_end_and_the_statement_below_stays() {
    assert_all_right(lines_of_a_body().iter().flat_map(|piece| {
        THE_LINE_BELOW.map(|behind| wrong_between(Entry::Body, piece, ["", behind], STATEMENT))
    }));
}

/// An assignment is a statement too, though its first word could be the value that's missing. It is one
/// where that makes it whole: `a.` above `b = 2` is `a.b = 2`, and a lambda may hold an assignment.
#[test]
fn a_line_that_breaks_off_above_an_assignment_is_one_error_at_its_end() {
    let mut pieces = lines_that_lack_something();
    pieces.retain(|(line, ..)| !line.contains("=>"));
    pieces.extend(lines_with_an_open_bracket());
    pieces.extend(lines_with_an_open_brace());
    assert_all_right(pieces.iter().flat_map(|piece| {
        ["\n§", "\n\n§", " <!-- a note -->\n§"]
            .map(|behind| wrong_between(Entry::Body, piece, ["", behind], "below = 2\n"))
    }));
}

#[test]
fn a_line_that_breaks_off_above_the_end_of_its_block_is_one_error_at_its_end() {
    assert_all_right(lines_of_a_body().iter().flat_map(|piece| {
        THE_END_OF_ITS_BLOCK.map(|around| wrong_between(Entry::Body, piece, around, STATEMENT))
    }));
}

#[test]
fn a_line_that_breaks_off_in_front_of_a_brace_or_a_semicolon_is_one_error_there() {
    let pieces = [lines_that_lack_something(), lines_that_end_in_a_dot()].concat();
    assert_all_right(pieces.iter().flat_map(|piece| {
        AN_END_ON_THE_LINE.map(|around| wrong_between(Entry::Body, piece, around, STATEMENT))
    }));
}

/// What stands behind a `;` is read as a part of the open bracket, so only the errors are compared there.
/// Right behind the bracket or a comma, the `;` is a second mistake in it.
#[test]
fn a_bracket_left_open_in_front_of_a_brace_or_a_semicolon_is_one_error_at_it() {
    let pieces = lines_with_an_open_bracket();
    assert_all_right(pieces.iter().flat_map(|(line, says, fix)| {
        let Fix::To(fixed) = fix else {
            panic!("{line:?} has a fix")
        };
        AN_END_ON_THE_LINE.map(|[before, behind]| {
            let put = |line: &str| format!("{before}{line}{}", behind.replace('§', STATEMENT));
            let (text, fixed) = (put(line), put(fixed));
            if behind.contains(';') && line.ends_with(['»', ',']) {
                wrong_errors(Entry::Body, &text, says, Fix::Any)
            } else {
                wrong_errors(Entry::Body, &text, says, Fix::To(&fixed))
            }
        })
    }));
}

#[test]
fn a_declaration_that_breaks_off_is_one_error_at_its_end_and_the_one_below_stays() {
    assert_all_right(lines_of_a_file().iter().flat_map(|piece| {
        THE_LINE_BELOW.map(|behind| wrong_between(Entry::File, piece, ["", behind], DECLARATION))
    }));
}

/// A bracket that's open there has no fix: more than its other half may be missing, since the text ends.
#[test]
fn a_last_line_that_breaks_off_is_one_error_at_its_end() {
    let of_a_body = lines_of_a_body()
        .into_iter()
        .map(|piece| (Entry::Body, piece));
    let of_a_file = lines_of_a_file()
        .into_iter()
        .map(|piece| (Entry::File, piece));
    assert_all_right(of_a_body.chain(of_a_file).flat_map(|(entry, piece)| {
        let (line, says, fix) = piece;
        let is_open_bracket = !unmark(line).1.is_empty();
        let fix = if is_open_bracket { Fix::No } else { fix };
        let piece = (line, says, fix);
        THE_END_OF_THE_FILE.map(|behind| wrong_between(entry, &piece, ["", behind], ""))
    }));
}
