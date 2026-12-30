//! `self` in a method never changes, so a test of it, or of a field behind it, "stays narrowed to the end of the code
//! the test covers, lambdas written there included" (Language specification → Expressions → How long a narrowing lasts,
//! rule 1).

use laros_diagnostics::messages::{T010, T014};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

/// A row is the method `go` of a record.
const PERSON: InProject<'static> = InProject {
    path: "lib/people.lr",
    item: "go",
    before: "\
record Person { string name; string? nick; Person? next; ((number) => void)? save }
function string greet(string name) { return name }
function void each(((number) => void) what) { what(1) }
impl Person {",
    after: "}",
    beside: &[],
    without_a_type: &[],
};

/// A row is the method `go` of a union with cases of its own.
const SHAPE: InProject<'static> = InProject {
    before: "\
union Shape = Circle(number radius) | Square(number width)
impl Shape {",
    ..PERSON
};

/// A row is the method `go` of a union of two records.
const WHO: InProject<'static> = InProject {
    before: "\
record Admin { string role }
record Guest { string name }
union Who = type Admin | type Guest
impl Who {",
    ..PERSON
};

fn may_be_null(found: &'static str) -> Says {
    T010::MaybeNull { found }.into()
}

#[test]
fn a_test_of_a_field_of_self_counts_behind_it() {
    PERSON.assert_types(&[
        (
            "function string go() { return if (self.nick != null) greet(self.nick) else \"\" }",
            &[
                "self: Person",
                "self.nick: string?",
                "null: string?",
                "self.nick != null: boolean",
                "self: Person",
                "self.nick: string",
                "greet(self.nick): string",
                "\"\": string",
                "if (self.nick != null) greet(self.nick) else \"\": string",
            ],
        ),
        (
            "function void go() { if (self.save != null) { self.save(3) } }",
            &[
                "self: Person",
                "self.save: ((number) => void)?",
                "null: ((number) => void)?",
                "self.save != null: boolean",
                "self: Person",
                "3: number",
                "self.save(3): void",
            ],
        ),
    ]);
    PERSON.assert_right(&[
        "function string go() {\n  if (self.nick == null) { return \"\" }\n  return greet(self.nick)\n}",
        // `self` never changes, so the test counts in what runs later too.
        "function void go() { if (self.save != null) { each((number n) => self.save(n)) } }",
        // A longer path, after a test of each part.
        "function string go() {\n  if (self.next != null && self.next.nick != null) { return greet(self.next.nick) }\n  return \"\"\n}",
    ]);
}

#[test]
fn a_test_says_which_case_self_is() {
    SHAPE.assert_types(&[(
        "function number go() {\n  if (self is Circle) { return self.radius }\n  return self.width\n}",
        &[
            "self: Shape",
            "self is Circle: boolean",
            "self: Shape",
            "self.radius: number",
            "self: Shape",
            "self.width: number",
        ],
    )]);
    WHO.assert_types(&[(
        "function string go() { return if (self is Admin) self.role else self.name }",
        &[
            "self: Who",
            "self is Admin: boolean",
            "self: Admin",
            "self.role: string",
            "self: Guest",
            "self.name: string",
            "if (self is Admin) self.role else self.name: string",
        ],
    )]);
}

#[test]
fn a_field_of_self_that_was_not_tested_may_be_null() {
    let before_nick = T014::NullableReceiver {
        inner: "Person",
        name: "nick",
    };
    PERSON.assert_mistakes(vec![
        (
            "function string go() { return greet(«self.nick») }",
            may_be_null("string?"),
            "function string go() { return greet(self.name) }",
        ),
        (
            "function void go() { «self.save»(3) }",
            may_be_null("((number) => void)?"),
            "function void go() { if (self.save != null) { self.save(3) } }",
        ),
        // Another field was tested, or the same one of another person.
        (
            "function string go() { return if (self.next != null) greet(«self.nick») else \"\" }",
            may_be_null("string?"),
            "function string go() { return if (self.next != null) greet(self.next.name) else \"\" }",
        ),
        (
            "function string? go() { return if (self.nick != null) «self.next.nick» else null }",
            before_nick.into(),
            "function string? go() { return if (self.next != null) self.next.nick else null }",
        ),
        (
            "function string go(Person other) { return if (other.nick != null) greet(«self.nick») else \"\" }",
            may_be_null("string?"),
            "function string go(Person other) { return if (other.nick != null) greet(other.nick) else \"\" }",
        ),
        // The code behind the branch.
        (
            "function string go() {\n  if (self.nick != null) { log.info(\"one\") }\n  return greet(«self.nick»)\n}",
            may_be_null("string?"),
            "function string go() {\n  if (self.nick == null) { return \"\" }\n  return greet(self.nick)\n}",
        ),
    ]);
}

#[test]
fn a_field_of_one_case_needs_a_test_of_self() {
    let of_a_case = |r#type, name, none, case| -> Says {
        let value = "self";
        T014::FieldNotInEachCase {
            r#type,
            name,
            none,
            value,
            case,
        }
        .into()
    };
    SHAPE.assert_mistakes(vec![(
        "function number go() { return «self.radius» }",
        of_a_case("Shape", "radius", "Square", "Circle"),
        "function number go() { return if (self is Circle) self.radius else 0 }",
    )]);
    WHO.assert_mistakes(vec![(
        "function string go() { return «self.role» }",
        of_a_case("Who", "role", "Guest", "Admin"),
        "function string go() { return if (self is Admin) self.role else \"\" }",
    )]);
}
