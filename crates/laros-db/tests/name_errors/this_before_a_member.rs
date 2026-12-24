//! JavaScript's `this.title`, and `this->title` as in PHP and C++: "`self` in an `impl`. Elsewhere the
//! value's own name: `title` for `this.title`" (API reference → 3.10 JavaScript globals and what replaces
//! them). An arrow behind it is a mistake of its own, and each says what stands in its place, so both
//! followed leave a program with no error.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error};

const COMPONENT: &str = "components/a.component.lr";

fn no_this(instead: &str) -> Expected {
    error(
        Code::F008,
        "Laros has no `this`",
        &format!("Use {instead}."),
    )
}

/// The error for the arrow alone, since `this.title` would be no advice.
fn no_arrow() -> Expected {
    error(Code::S149, "Laros has no `->`", "Write `.` instead.").rewritten_as(".")
}

/// Asserts that `«this»` and an arrow, `«->»`, in the `§` of `file` have the errors for them, and that the
/// member written as `laros` there has none.
#[track_caller]
fn assert_told(file: &str, member: &str, this: &Expected, laros: &str) {
    let dotted = format!("«this».{member}");
    println!("{file}");
    assert_errors(
        &[(COMPONENT, &file.replace('§', &dotted))],
        std::slice::from_ref(this),
    );
    let arrow = format!("«this»«->»{member}");
    assert_errors(
        &[(COMPONENT, &file.replace('§', &arrow))],
        &[this.clone(), no_arrow()],
    );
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
        let this = no_this(&format!("`{whole}`")).rewritten_as("self");
        assert_told(file, member, &this, &format!("self.{member}"));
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
        assert_told(file, "title", &no_this("`title`"), "title");
    }
}

#[test]
fn this_before_a_name_that_nothing_has_is_told_in_words() {
    let words = no_this("each value by its own name, like `title` for `this.title`");
    for file in [
        "component A() {\n  <p>@{«this».title}</p>\n}\n",
        "function string f() { return «this».title }\n",
        "function void f() { log.info(«this») }\n",
    ] {
        assert_errors(&[(COMPONENT, file)], std::slice::from_ref(&words));
    }
    let arrow = "function string f() { return «this»«->»title }\n";
    assert_errors(&[(COMPONENT, arrow)], &[words, no_arrow()]);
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
