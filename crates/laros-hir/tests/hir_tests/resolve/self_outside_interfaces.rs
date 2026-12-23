//! "In an interface, `Self` means the type that implements it. Anywhere else it's a compile
//! error, in an `impl` too, which writes the type's own name" (Language specification → Types →
//! Interfaces, rule 1). Each place a file can write a type is checked with a `Self`: one error
//! there, `F037`, and the name resolves to nothing, so nothing after it is reported.

use laros_diagnostics::Code;

use crate::resolve::where_names::not_its_type_parameter;
use crate::resolve::whole_file::{Found, resolve_whole_file};

fn self_at(at: &str) -> Found {
    Found {
        code: Code::F037,
        at: String::from(at),
        text: String::from("Self"),
        message: String::from(
            "`Self` is written only inside an interface, where it means the type that implements it",
        ),
        fix: String::from("Write the type's own name instead."),
    }
}

/// Asserts that `src`, at `path`, has one error at each `Self`, the places `at`, and no other,
/// and that its names are `names`.
fn assert_each_self_is_the_error(path: &str, src: &str, at: &[&str], names: &[&str]) {
    let found = resolve_whole_file(path, src);
    let expected: Vec<Found> = at.iter().map(|at| self_at(at)).collect();
    assert_eq!(found.errors, expected, "{src}");
    assert_eq!(found.names, names, "{src}");
}

#[test]
fn an_interfaces_functions_write_self_for_the_type_that_implements_it() {
    assert_each_self_is_the_error(
        "a.lr",
        "interface Shape {\n  function Self scaled(Self by, List<Self> all, void each(Self s))\n}\n",
        &[],
        &[
            "2:12 Self = the type that implements it",
            "2:24 Self = the type that implements it",
            "2:33 List = std List",
            "2:38 Self = the type that implements it",
            "2:49 void = std void",
            "2:59 Self = the type that implements it",
        ],
    );
}

#[test]
fn an_impls_functions_and_heads_write_the_types_own_name() {
    assert_each_self_is_the_error(
        "a.lr",
        concat!(
            "record Counter { number n }\n",
            "impl Counter {\n",
            "  function Self add(Self other) {\n",
            "    Self sum = other\n",
            "    return sum\n",
            "  }\n",
            "}\n",
        ),
        &["3:12", "3:21", "4:5"],
        &[
            "1:18 number = std number",
            "2:6 Counter = record Counter",
            "3:12 Self = unknown",
            "3:21 Self = unknown",
            "4:5 Self = unknown",
            "4:16 other = local 3:26",
            "5:12 sum = local 4:10",
        ],
    );
    assert_each_self_is_the_error(
        "a.lr",
        "impl Self {\n}\n",
        &["1:6"],
        &["1:6 Self = unknown"],
    );
    assert_each_self_is_the_error(
        "a.lr",
        "interface Shape {\n  function number area()\n}\nimpl Shape for Self {\n}\n",
        &["4:16"],
        &[
            "2:12 number = std number",
            "4:6 Shape = interface Shape",
            "4:16 Self = unknown",
        ],
    );
    assert_each_self_is_the_error(
        "a.lr",
        "record R { number n }\nimpl Self for R {\n}\n",
        &["2:6"],
        &[
            "1:12 number = std number",
            "2:6 Self = unknown",
            "2:15 R = record R",
        ],
    );
}

/// A function's types, each inside another type too, and a function type's. Its `where` names
/// nothing of the function's own, which is an error of its own beside the `Self` after it.
#[test]
fn a_functions_every_type_is_an_error_at_its_self() {
    let src =
        "function Self f(Self a, List<Self> b, (Self) => Self? c) where T is Self { return a }\n";
    let found = resolve_whole_file("a.lr", src);
    assert_eq!(
        found.errors,
        [
            self_at("1:10"),
            self_at("1:17"),
            self_at("1:30"),
            self_at("1:40"),
            self_at("1:49"),
            not_its_type_parameter("1:64", "T", None),
            self_at("1:69"),
        ]
    );
    assert_eq!(
        found.names,
        [
            "1:10 Self = unknown",
            "1:17 Self = unknown",
            "1:25 List = std List",
            "1:30 Self = unknown",
            "1:40 Self = unknown",
            "1:49 Self = unknown",
            "1:64 T = unknown",
            "1:69 Self = unknown",
            "1:83 a = local 1:22",
        ]
    );
    assert_each_self_is_the_error(
        "a.lr",
        "function void f(void each(Self a)) { }\n",
        &["1:27"],
        &[
            "1:10 void = std void",
            "1:17 void = std void",
            "1:27 Self = unknown",
        ],
    );
}

#[test]
fn a_declaration_that_writes_self_is_an_error_at_each() {
    let cases: [(&str, &str, &[&str], &[&str]); 11] = [
        (
            "a.lr",
            "record R { Self a; Self? b }\n",
            &["1:12", "1:20"],
            &["1:12 Self = unknown", "1:20 Self = unknown"],
        ),
        (
            "a.lr",
            "union U = type Self | C(Self a)\n",
            &["1:16", "1:25"],
            &["1:16 Self = unknown", "1:25 Self = unknown"],
        ),
        (
            "a.lr",
            "newtype N(Self)\n",
            &["1:11"],
            &["1:11 Self = unknown"],
        ),
        ("a.lr", "Self c = 1\n", &["1:1"], &["1:1 Self = unknown"]),
        (
            "a.server.lr",
            "@maxAge(3d)\ncookie Self c\n",
            &["2:8"],
            &["2:8 Self = unknown"],
        ),
        (
            "a.server.lr",
            "metric Counter<Self> c\n",
            &["1:16"],
            &["1:8 Counter = std Counter", "1:16 Self = unknown"],
        ),
        (
            "auth.server.lr",
            "@maxAge(3d)\nsession Self\n",
            &["2:9"],
            &["2:9 Self = unknown"],
        ),
        (
            "db/a.lr",
            "tag T(Self a)\n",
            &["1:7"],
            &["1:7 Self = unknown"],
        ),
        (
            "blog.content.lr",
            "collection B from \"content/*.md\" { Self o }\n",
            &["1:36"],
            &["1:36 Self = unknown"],
        ),
        (
            "app.config.lr",
            "config {\n  env { Self a }\n}\n",
            &["2:9"],
            &["2:9 Self = unknown"],
        ),
        (
            "routes/page.lr",
            "page P(Self a) { <p>a</p> }\n",
            &["1:8"],
            &["1:8 Self = unknown"],
        ),
    ];
    for (path, src, at, names) in cases {
        assert_each_self_is_the_error(path, src, at, names);
    }
}

/// Code writes a type in a declaration, in a lambda's parameters, after `is`, and in a call's type
/// arguments.
#[test]
fn code_that_writes_self_as_a_type_is_an_error_at_each() {
    assert_each_self_is_the_error(
        "a.lr",
        concat!(
            "record R { number n }\n",
            "impl R {\n",
            "  function boolean f(List<R> all) {\n",
            "    Self one = all[0]\n",
            "    List<R> some = all.filter((Self r) => r is Self)\n",
            "    return firstN<Self>(some) == one\n",
            "  }\n",
            "}\n",
            "function T firstN<T>(List<T> items) { return items[0] }\n",
        ),
        &["4:5", "5:32", "5:48", "6:19"],
        &[
            "1:12 number = std number",
            "2:6 R = record R",
            "3:12 boolean = std boolean",
            "3:22 List = std List",
            "3:27 R = record R",
            "4:5 Self = unknown",
            "4:16 all = local 3:30",
            "5:5 List = std List",
            "5:10 R = record R",
            "5:20 all = local 3:30",
            "5:32 Self = unknown",
            "5:43 r = local 5:37",
            "5:48 Self = unknown",
            "6:12 firstN = function firstN",
            "6:19 Self = unknown",
            "6:25 some = local 5:13",
            "6:34 one = local 4:10",
            "9:10 T = type parameter T",
            "9:22 List = std List",
            "9:27 T = type parameter T",
            "9:46 items = local 9:30",
        ],
    );
}
