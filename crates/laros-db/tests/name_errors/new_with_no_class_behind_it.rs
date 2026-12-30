//! `User user = new()`, C#'s short `new`, which makes a value of the type that's declared for it (API
//! reference → 3.10 JavaScript globals and what replaces them). A `new` before a class's name is in
//! `new_before_a_class.rs`.

use crate::{Expected, assert_errors, assert_no_errors, not_laros, unknown, unknown_or_text};

const LR: &str = "lib/a.lr";
const SERVER: &str = "lib/a.server.lr";
const COMPONENT: &str = "components/a.component.lr";
const STORE: &str = "lib/a.store.lr";

fn no_new() -> Expected {
    not_laros("new")
}

/// The declarations that the types below are of.
const TYPES: &str = concat!(
    "import * as ui from \"some-package\"\n",
    "import { Card } from \"some-package\"\n",
    "record User { string id = \"\" }\n",
    "record Page<T> { List<T> items = [] }\n",
    "newtype Email(string)\n",
);

/// A type, and a value of it, with `…` for what only the program knows.
const DECLARED: [(&str, &str); 14] = [
    ("User", "User { … }"),
    ("User?", "User { … }"),
    ("Page<User>", "Page { … }"),
    ("Card", "Card { … }"),
    ("ui.Card", "ui.Card { … }"),
    ("Email", "Email(…)"),
    ("List<User>", "[]"),
    ("List<List<string>>?", "[]"),
    ("Map<string, User>", "{}"),
    ("Set<string>", "Set()"),
    ("string", "\"\""),
    ("number", "0"),
    ("number?", "0"),
    ("boolean", "false"),
];

/// Where a value has its type written before its name, with `TYPE` for it and `§` for the value.
const TYPED: [(&str, &str); 14] = [
    (
        LR,
        "function void go() {\n  TYPE it = §\n  log.info(it)\n}\n",
    ),
    (LR, "function void go() { mut TYPE it = §; log.info(it) }\n"),
    (
        LR,
        "function void go(boolean a) {\n  if (a) {\n    TYPE it = §\n    log.info(it)\n  }\n}\n",
    ),
    (
        LR,
        "function void go(List<number> l) { l.forEach((number a) => { TYPE it = §; log.info(it, a) }) }\n",
    ),
    (LR, "function void go(TYPE it = §) { log.info(it) }\n"),
    (
        LR,
        "function void go() {\n  function void inner(TYPE it = §) { log.info(it) }\n  inner()\n}\n",
    ),
    (LR, "TYPE it = §\n"),
    (SERVER, "export TYPE it = §\n"),
    (LR, "record Holder { number a; TYPE it = § }\n"),
    (STORE, "store Theme { mut TYPE it = § }\n"),
    (COMPONENT, "component C(TYPE it = §) {\n  <p>@{it}</p>\n}\n"),
    (
        COMPONENT,
        "component C() {\n  TYPE it = §\n  <p>@{it}</p>\n}\n",
    ),
    (
        COMPONENT,
        "component C() {\n  mut TYPE it = §\n  <p>@{it}</p>\n}\n",
    ),
    (
        COMPONENT,
        "component C() {\n  mount TYPE it = §\n  <p>@{it}</p>\n}\n",
    ),
];

/// Where no type stands beside the value. Each has a `User` called `user`.
const UNTYPED: [(&str, &str); 12] = [
    (LR, "function void go(User user) { log.info(§, user) }\n"),
    (
        LR,
        "function User go(User user) { log.info(user); return § }\n",
    ),
    (LR, "function void go(User user) { log.info([§, user]) }\n"),
    (LR, "function void go(User user) { log.info(user ?? §) }\n"),
    (LR, "function void go(User user) { log.info(user == §) }\n"),
    (
        LR,
        "function void go(User user) {\n  mut User other = user\n  other = §\n  log.info(other)\n}\n",
    ),
    (
        LR,
        "function void go(User user) { log.info(Page { items: [user], next: § }) }\n",
    ),
    (
        LR,
        "function void go(User user, boolean a) {\n  User other = if (a) user else §\n  log.info(other)\n}\n",
    ),
    (
        LR,
        "function void go(User user) { string id = §.id; log.info(id, user) }\n",
    ),
    (
        LR,
        "function void go(User user, List<User> users) { log.info(users.map((User u) => §), user) }\n",
    ),
    (
        LR,
        "function void go(User user) { log.info(\"@{§} @{user}\") }\n",
    ),
    (
        COMPONENT,
        "component C(User user) { <p title=@{user.id}>@{§}</p> }\n",
    ),
];

/// What C# gives a constructor.
const GIVEN: [&str; 4] = ["", "\"a\"", "1, \"a\"", "id: \"a\""];

fn with(place: &str, value: &str) -> String {
    format!("{TYPES}{}", place.replace('§', value))
}

#[test]
fn a_new_for_a_declared_type_is_one_error() {
    for (path, place) in TYPED {
        for (ty, _) in DECLARED {
            let place = place.replace("TYPE", ty);
            for given in GIVEN {
                println!("{ty} new({given}) in {place}");
                let file = with(&place, &format!("«new»({given})"));
                assert_errors(&[(path, &file)], &[no_new()]);
            }
        }
    }
}

#[test]
fn a_new_with_no_type_beside_it_is_one_error() {
    for (path, place) in UNTYPED {
        for given in GIVEN {
            println!("new({given}) in {place}");
            let file = with(place, &format!("«new»({given})"));
            assert_errors(&[(path, &file)], &[no_new()]);
        }
    }
}

#[test]
fn a_value_of_each_declared_type_has_no_error() {
    for (path, place) in TYPED {
        for (ty, value) in DECLARED {
            let value = value.replace("{ … }", "{ }").replace('…', "\"a\"");
            let place = place.replace("TYPE", ty);
            println!("{value} in {place}");
            assert_no_errors(&[(path, &with(&place, &value))]);
        }
    }
    for (path, place) in UNTYPED {
        for value in ["User { id: \"a\" }", "[]"] {
            println!("{value} in {place}");
            assert_no_errors(&[(path, &with(place, value))]);
        }
    }
}

/// What the parentheses hold is looked up as ever, and so is the type before the name.
#[test]
fn another_mistake_beside_such_a_new_is_an_error_of_its_own() {
    for (declaration, errors) in [
        (
            "User it = «new»(«wrong1»)",
            [no_new(), unknown_or_text("wrong1")],
        ),
        (
            "List<User> it = «new»(«wrong1», 5)",
            [no_new(), unknown_or_text("wrong1")],
        ),
        ("User it = [«new»(), «new»()]", [no_new(), no_new()]),
    ] {
        println!("{declaration}");
        let place = "function void go() {\n  §\n  log.info(it)\n}\n";
        assert_errors(&[(LR, &with(place, declaration))], &errors);
    }
}

/// "One that your file declares or imports is yours", as `new` below is.
#[test]
fn a_function_of_the_programs_own_called_new_has_no_error() {
    for own in [
        "function User new(string id = \"a\") { return User { id: id } }\n",
        "import { new } from \"./b\"\n",
        "import new from \"people\"\n",
        "import * as people from \"people\"\n",
    ] {
        let new = if own.contains("* as") {
            "people.new"
        } else {
            "new"
        };
        // An import stands above the declarations.
        let in_file = |file: String| {
            if own.starts_with("import") {
                format!("{own}{file}")
            } else {
                format!("{file}{own}")
            }
        };
        let other = "function string new(string id = \"a\") { return id }\n";
        for (path, place) in TYPED {
            for value in ["new()", "new(\"a\")"] {
                let place = place.replace("TYPE", "User");
                let value = value.replace("new", new);
                println!("{own}{value} in {place}");
                let file = in_file(with(&place, &value));
                assert_no_errors(&[
                    (path, &file),
                    ("lib/b.lr", other),
                    ("components/b.lr", other),
                ]);
            }
        }
        for (path, place) in UNTYPED {
            println!("{own}{place}");
            let file = in_file(with(place, &format!("{new}(\"a\")")));
            assert_no_errors(&[
                (path, &file),
                ("lib/b.lr", other),
                ("components/b.lr", other),
            ]);
        }
    }
    for file in [
        "function void go((string) => User new) { User it = new(\"a\"); log.info(it, new(\"b\")) }\n",
        "function void go() {\n  function User new() { return User { id: \"a\" } }\n  User it = new()\n  log.info(it, new())\n}\n",
        "impl User {\n  function User new() { return User { id: self.id } }\n  function User twice() { User it = self.new(); return it.new() }\n}\n",
        "interface Maker { function User new() }\nfunction void go<T>(T maker) where T is Maker { User it = maker.new(); log.info(it) }\n",
    ] {
        println!("{file}");
        assert_no_errors(&[(LR, &format!("{TYPES}{file}"))]);
    }
}

/// `new` is no keyword of Laros, so what else a program calls that is a name as any other.
#[test]
fn a_field_or_a_value_called_new_has_no_error() {
    for file in [
        "record Change { string old; string new }\nfunction string go(Change change) { return change.new }\n",
        "record Change { string old; string new = \"\" }\nfunction Change go(string a) { return Change { old: a, new: a } }\n",
        "record Change { string old\n  string new\n}\nfunction Change go(Change change) { return change.with(new: change.old) }\n",
        "function void go(string old, string new) { log.info(old, new, new.length, \"@{new}\") }\n",
        "function void go(string old, string new = \"a\") { log.info(old, new) }\nfunction void stop() { go(\"a\", new: \"b\") }\n",
        "function void go() {\n  mut number new = 0\n  new = new + 1\n  new += 1\n  if (new == 2) { return }\n  log.info((new), [new])\n}\n",
        "number new = 1\nfunction number go() { return new }\n",
        "function void go(List<string> l) { for (string new of l) { log.info(new) }; l.forEach((string new) => log.info(new)) }\n",
        "function Map<string, number> go() { return { \"new\": 1 } }\n",
    ] {
        println!("{file}");
        assert_no_errors(&[(LR, file)]);
    }
}

/// By itself it may as well be a variable that nobody declared.
#[test]
fn a_new_that_is_not_called_is_a_name_like_any_other() {
    for (uses, expected) in [
        ("log.info(«new»)", unknown_or_text("new")),
        ("User it = «new»", unknown("new", None)),
        ("log.info(«new».size)", unknown("new", None)),
        ("log.info([«new», 1])", unknown_or_text("new")),
    ] {
        println!("{uses}");
        let file = with("function void go() { § }\n", uses);
        assert_errors(&[(LR, &file)], &[expected]);
    }
}
