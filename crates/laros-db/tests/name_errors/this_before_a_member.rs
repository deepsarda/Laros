//! JavaScript's `this.title`, and `this->title` as in PHP and C++: "`self` in an `impl`. Elsewhere the
//! value's own name: `title` for `this.title`" (API reference → 3.10 JavaScript globals and what replaces
//! them). An arrow behind it is a mistake of its own, which shows once `this` is mended, since a line shows
//! one error. Each says what stands in its place, so both followed leave a program with no error.

use laros_diagnostics::{NoteId, messages::S149};

use crate::{Expected, assert_errors, assert_no_errors, error, not_laros};

const COMPONENT: &str = "components/a.component.lr";

/// The error for the arrow, whose advice is the member with a `.`.
fn no_arrow(whole: &str) -> Expected {
    let advice = NoteId::WriteInstead.with([whole]);
    error(S149 {
        word: "->",
        fix: advice,
    })
    .rewritten_as(".")
}

/// Asserts that `«this»` in the `§` of `file` has the error `this`, the one for it with that sign behind it,
/// before a `.` and before an arrow, and that the member written as `laros` there has none.
#[track_caller]
fn assert_told(file: &str, member: &str, this: impl Fn(&str) -> Expected, laros: &str) {
    let dotted = format!("«this».{member}");
    println!("{file}");
    assert_errors(&[(COMPONENT, &file.replace('§', &dotted))], &[this(".")]);
    let arrow = format!("«this»->{member}");
    assert_errors(&[(COMPONENT, &file.replace('§', &arrow))], &[this("->")]);
    assert_no_errors(&[(COMPONENT, &file.replace('§', laros))]);
}

#[test]
fn this_in_an_impl_is_self() {
    let file = concat!(
        "record User { string name; List<string> tags }\n",
        "impl User {\n",
        "  function string named() { return self.name }\n",
        "  function void f() { log.info(§) }\n",
        "}\n",
    );
    for (member, whole) in [
        ("name", "self.name"),
        ("tags.length", "self.tags"),
        ("named()", "self.named"),
    ] {
        let this = |_: &str| not_laros("this").rewritten_as("self");
        assert_told(file, member, this, &format!("self.{member}"));
        let mended = format!("self«->»{member}");
        assert_errors(
            &[(COMPONENT, &file.replace('§', &mended))],
            &[no_arrow(whole)],
        );
    }
}

/// A class's fields are a component's props and state, a function's parameters and its values.
#[test]
fn this_elsewhere_is_the_own_name_of_the_value() {
    for file in [
        "component A(string title) {\n  <p>@{§}</p>\n}\n",
        "component A() {\n  mut string title = \"b\"\n  <p>@{§}</p>\n}\n",
        "component A(string title) {\n  <button on:click=@{() => log.info(§)}>b</button>\n}\n",
        "function string f(string title) { return § }\n",
        "function string f() {\n  string title = \"b\"\n  return §\n}\n",
    ] {
        let this = |sign: &str| not_laros("this").rewritten_with(&format!("{sign}title"), "title");
        assert_told(file, "title", this, "title");
    }
}

#[test]
fn this_before_a_name_that_nothing_has_has_no_edit() {
    for file in [
        "component A() {\n  <p>@{«this».title}</p>\n}\n",
        "function string f() { return «this».title }\n",
        "function void f() { log.info(«this») }\n",
    ] {
        assert_errors(&[(COMPONENT, file)], &[not_laros("this")]);
    }
    let arrow = "function string f() { return «this»->title }\n";
    assert_errors(&[(COMPONENT, arrow)], &[not_laros("this")]);
}

/// `self` where a method has it, and a value called `this`, since "the words aren't keywords".
#[test]
fn self_and_a_value_called_this_have_no_error() {
    assert_no_errors(&[(
        COMPONENT,
        concat!(
            "record User { string name; User? owner }\n",
            "impl User {\n",
            "  function string f() { return self.owner?.name ?? self.name }\n",
            "  function string g() { return self.f() }\n",
            "}\n",
            "function string h(User this) { return this.name }\n",
        ),
    )]);
}
