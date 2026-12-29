//! A function of an `impl` reaches the fields and the functions of its type through `self`, "the value the
//! method was called on" (Language specification → Types → Interfaces, rule 2). A name that nothing else
//! declares and that the type has lacks its `self.`.

use laros_diagnostics::{NoteId, messages::F007};

use crate::{Expected, assert_errors, assert_no_errors, error, unknown_or_text};

/// `name`, which is `kind` of `ty`. A variable may be meant too, so the quick fix isn't a safe one.
fn of_self(name: &str, kind: NoteId, ty: &str) -> Expected {
    error(F007::OfSelf {
        name,
        kind,
        r#type: ty,
    })
    .rewritten_to_do(&format!("self.{name}"))
}

/// A field of `User`.
fn field(name: &str) -> Expected {
    of_self(name, NoteId::AField, "User")
}

/// A function of `User`.
fn function(name: &str) -> Expected {
    of_self(name, NoteId::AFunction, "User")
}

/// The type `User`, and an `impl` of it with the function `f`, whose body is `body`.
fn user(body: &str) -> String {
    format!(
        "record User {{ string first; string last; List<string> tags }}\n\nimpl User {{\n  \
         function string fullName() {{ return self.first }}\n  \
         function void f() {{\n    {body}\n  }}\n}}\n"
    )
}

#[test]
fn a_field_or_a_function_without_its_self_is_offered_with_it() {
    for (body, expected) in [
        ("log.info(«first»)", field("first")),
        ("log.info(\"Hello, @{«first»}!\")", field("first")),
        ("string short = «first».trim()", field("first")),
        ("if («tags».length > 1) { log.info(\"a\") }", field("tags")),
        (
            "for (string tag of «tags») { log.info(tag) }",
            field("tags"),
        ),
        (
            "log.info(self.tags.filter((string tag) => tag != «last»).length)",
            field("last"),
        ),
        ("log.info(«fullName»().trim())", function("fullName")),
    ] {
        println!("{body}");
        assert_errors(&[("lib/user.lr", &user(body))], &[expected]);
    }
}

#[test]
fn each_name_on_a_line_lacks_its_own_self() {
    let file = user("log.info(\"@{«first»} @{«last»}\")");
    assert_errors(&[("lib/user.lr", &file)], &[field("first"), field("last")]);
}

/// The functions of every `impl` of a type can be called on it, an interface's too.
#[test]
fn the_functions_of_an_interfaces_impl_are_offered_too() {
    let file = r#"interface Named { function string label() }

record User { string first }

impl Named for User {
  function string label() { return self.first }
}

impl User {
  function string shout() { return «label»().toUpperCase() }
}
"#;
    assert_errors(&[("lib/user.lr", file)], &[function("label")]);
}

/// Outside of an `impl`, and in a parameter's default, there's no `self`.
#[test]
fn where_there_is_no_self_a_fields_name_is_unknown() {
    for function in [
        "function string f() { return «first» }",
        "impl User {\n  function string f(string name = «first») { return name }\n}",
    ] {
        let file = format!("record User {{ string first }}\n\n{function}\n");
        assert_errors(&[("lib/user.lr", &file)], &[unknown_or_text("first")]);
    }
}

/// A local, a parameter, a lambda's variable and a name of the file come first, whatever the type has.
#[test]
fn what_is_declared_with_a_fields_name_is_meant() {
    for body in [
        "string first = self.first.trim()\n    log.info(first)",
        "mut string first = self.first\n    first = \"tea\"\n    log.info(first)",
        "log.info(self.tags.filter((string first) => first != self.first).length)",
        "for (string first of self.tags) { log.info(first) }",
    ] {
        println!("{body}");
        assert_no_errors(&[("lib/user.lr", &user(body))]);
    }
    assert_no_errors(&[(
        "lib/user.lr",
        r#"string last = "Rao"

record User { string first; string last }

impl User {
  function string named(string first) { return "@{first} @{last}" }
}
"#,
    )]);
}
