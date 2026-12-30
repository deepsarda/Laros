//! The names an attribute's arguments write, in the places a declaration's own attributes and
//! its parameters' (`signature_scope`) don't cover: a statement's, a union's, a tag's, and an
//! `env` entry's (Compiler → 10. The front end → Name resolution → Scopes inside a body: "An
//! attribute's arguments see the file's scope plus the declaration's parameters"). A few
//! arguments name something no scope holds, a lint, a field or a destination, and are left for
//! the check that knows those names.

use crate::resolve::whole_file::{Found, from_a_package, not_declared, resolve_whole_file};

/// A file's path and text, the error of each name it writes that no scope holds, and what every
/// name of it means.
type Case<'a> = (&'a str, &'a str, Vec<Found>, &'a [&'a str]);

#[test]
fn an_unknown_name_in_an_attributes_argument_is_the_error_wherever_the_attribute_stands() {
    let cases: [Case<'_>; 4] = [
        (
            "a.lr",
            "function void f() {\n  @allow(noUnusedValue, wy) number n = 1\n}\n",
            vec![not_declared("2:25", "wy")],
            &[
                "1:10 void = std void",
                "2:25 wy = unknown",
                "2:29 number = std number",
            ],
        ),
        (
            "a.lr",
            "union E = @status(cod) A | @named(nam) B(@named(nm) string s)\n",
            vec![
                not_declared("1:19", "cod"),
                not_declared("1:35", "nam"),
                not_declared("1:49", "nm"),
            ],
            &[
                "1:19 cod = unknown",
                "1:35 nam = unknown",
                "1:49 nm = unknown",
                "1:53 string = std string",
            ],
        ),
        (
            "app.config.lr",
            "config {\n  env { @masked(nope) string a }\n}\n",
            vec![from_a_package("2:17", "nope")],
            &["2:17 nope = unknown", "2:23 string = std string"],
        ),
        (
            "db/a.lr",
            "tag T(@owner(nope) string id)\n",
            vec![not_declared("1:14", "nope")],
            &["1:14 nope = unknown", "1:20 string = std string"],
        ),
    ];
    for (path, src, errors, names) in cases {
        let file = resolve_whole_file(path, src);
        assert_eq!(file.errors, errors, "{src}");
        assert_eq!(file.names, names, "{src}");
    }
}

/// `@identity(user: userId)` names a field, `@allow(unusedSelector, …)` a lint, and
/// `@writes(stripe)` a destination of the config file. None of them is a name of the file's scope,
/// so none has an error here, and a value by the name of the field isn't meant. The type of what
/// the provider returns says which fields there are. A tag in the same place is the file's.
#[test]
fn an_argument_that_names_a_field_a_lint_or_a_destination_is_no_name_in_scope() {
    let cases: [(&str, &str, &[&str]); 4] = [
        (
            "auth.server.lr",
            concat!(
                "record Visitor { string userId }\n",
                "@maxAge(3d)\n",
                "session Visitor\n",
                "string userId = \"u1\"\n",
                "@identity(user: userId)\n",
                "function Visitor? visitor(Visitor data) { return data }\n",
            ),
            &[
                "1:18 string = std string",
                "3:9 Visitor = record Visitor",
                "4:1 string = std string",
                "5:17 userId = a field, by the record around it",
                "6:10 Visitor = record Visitor",
                "6:27 Visitor = record Visitor",
                "6:50 data = local 6:35",
            ],
        ),
        (
            "components/c.component.lr",
            "@allow(unusedSelector, \"why\")\ncomponent C() { <p>a</p> }\n",
            &[],
        ),
        (
            "a.server.lr",
            "@writes(stripe)\nfunction void pay() { }\n",
            &["2:10 void = std void"],
        ),
        (
            "db/a.lr",
            "tag Todos\n@writes(Todos)\nfunction void add() { }\n",
            &["2:9 Todos = tag Todos", "3:10 void = std void"],
        ),
    ];
    for (path, src, names) in cases {
        let file = resolve_whole_file(path, src);
        assert_eq!(file.errors, [], "{src}");
        assert_eq!(file.names, names, "{src}");
    }
}
