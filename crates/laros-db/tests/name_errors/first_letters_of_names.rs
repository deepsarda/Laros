//! "A name with the wrong first letter is one error, where it's declared, and it's still declared:
//! its uses as a type, a call, a case or a tag's name give no error of their own" (Language
//! specification → Lexical structure → Names, rule 7). Rules 4 and 5 say which names start with an uppercase letter and which with a lowercase one,
//! and each kind they list is a line of a table here.
//!
//! Each line is a small project that declares the name and uses it. With the wrong name it has the
//! one error, whose advice is the right name, and with the right one in its place it has none.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, compare, error};

/// A project that declares a name and uses it.
struct Declared {
    /// What the message calls the names of this kind.
    kind: &'static str,
    path: &'static str,
    /// The file, with `§` for the name, and marks around the one that declares it.
    file: &'static str,
    wrong: &'static str,
    right: &'static str,
}

const fn declared(
    kind: &'static str,
    path: &'static str,
    file: &'static str,
    [wrong, right]: [&'static str; 2],
) -> Declared {
    Declared {
        kind,
        path,
        file,
        wrong,
        right,
    }
}

const LR: &str = "lib/a.lr";
const SERVER: &str = "lib/a.server.lr";
const COMPONENT: &str = "components/a.component.lr";
const STORE: &str = "components/a.store.lr";
const DATABASE: &str = "db/a.lr";

/// "These names must start with an uppercase letter" (rule 4).
#[rustfmt::skip]
const UPPERCASE: &[Declared] = &[
    declared("record", LR, "record «§» { string id }\nfunction List<§> all(§ one) { return [one] }\n", ["todo", "Todo"]),
    declared("record", LR, "record «§» { string id }\nfunction string f(§ one) { return one.id }\n", ["todo_item", "Todo_item"]),
    declared("record", LR, "record «§» { string id }\nfunction string f(§ one) { return one.id }\n", ["_todo", "Todo"]),
    declared("union", LR, "union «§» = Open | Shut\nfunction § same(§ s) { return s }\n", ["state", "State"]),
    declared("newtype", LR, "newtype «§»(string)\nfunction § make(§? e) { return e ?? §(\"a\") }\n", ["email", "Email"]),
    declared("interface", LR, "interface «§» { function string label() }\nrecord R { string s }\nimpl § for R { function string label() { return self.s } }\n", ["labeled", "Labeled"]),
    declared("collection", "recipes.content.lr", "collection «§» from \"recipes/*.md\" { string title }\nfunction List<§> all() { return content.§.all() }\n", ["recipe", "Recipe"]),
    declared("type parameter", LR, "function § first<«§»>(List<§> items, § other) { return items.first() ?? other }\n", ["t", "T"]),
    declared("type parameter", LR, "record Box<«§»> { § value; List<§> more }\n", ["item", "Item"]),
    declared("type parameter", LR, "union Maybe<«§»> = Some(§ value) | Nope\n", ["t", "T"]),
    declared("type parameter", LR, "function number f() {\n  function § g<«§»>(§ a) { return a }\n  return g(1)\n}\n", ["t", "T"]),
    declared("type parameter", COMPONENT, "component A<«§»>(List<§> l) { <p>a</p> }\n", ["t", "T"]),
    declared("case", LR, "union Shape = «§» | Square\nfunction Shape make() { return § }\n", ["circle", "Circle"]),
    declared("case", LR, "union Shape = «§»(number r) | Square\nfunction Shape make() { return §(2) }\n", ["circle", "Circle"]),
    declared("case", LR, "union Shape = Square | Round | «§»\nfunction Shape make() { return Shape.§ }\n", ["circle", "Circle"]),
    declared("component", COMPONENT, "component «§»() { <p>a</p> }\ncomponent B() { <div><§ /></div> }\n", ["card", "Card"]),
    declared("page", "routes/page.lr", "page «§»() { <p>a</p> }\n", ["home", "Home"]),
    declared("layout", "routes/layout.lr", "layout «§»(Markup children) { <main>@{children}</main> }\n", ["frame", "Frame"]),
    declared("store", STORE, "store «§» { mut number count = 0 }\nfunction number twice() uses § { return §.count * 2 }\n", ["cart", "Cart"]),
    declared("tag", DATABASE, "tag «§»(string owner)\n@reads(§(owner: owner))\nfunction number all(string owner) { return 1 }\n", ["todos", "Todos"]),
    declared("theme", "tokens.lr", "tokens { color { text: \"#000\" } }\ntheme «§» { color { text: \"#fff\" } }\n", ["dark", "Dark"]),
];

/// "Every other name must start with a lowercase letter or `_`" (rule 5).
#[rustfmt::skip]
const LOWERCASE: &[Declared] = &[
    declared("function", LR, "function number «§»(number n) { return n }\nfunction number twice() { return §(1) + §(2) }\n", ["Total", "total"]),
    declared("function", SERVER, "expose function number «§»() { return 1 }\nfunction number twice() { return §() * 2 }\n", ["Total", "total"]),
    declared("function", LR, "function number f() {\n  function number «§»() { return 1 }\n  return §()\n}\n", ["Total", "total"]),
    declared("function", STORE, "store Cart {\n  function number «§»() { return 1 }\n  function number twice() { return §() * 2 }\n}\n", ["Total", "total"]),
    declared("function", LR, "record R { string s }\nimpl R { function string «§»() { return self.s } }\nfunction string f(R r) { return r.§() }\n", ["Label", "label"]),
    declared("function", LR, "interface I { function string «§»() }\n", ["Label", "label"]),
    declared("constant", LR, "number «§» = 3\nfunction number f() { return § }\n", ["MAX_SIZE", "maxSize"]),
    declared("function", LR, "function number «§»() { return 1 }\nfunction number twice() { return §() * 2 }\n", ["URLBase", "urlBase"]),
    declared("constant", LR, "function number f() {\n  number «§» = 3\n  return § + §\n}\n", ["Limit", "limit"]),
    declared("variable", LR, "function number f() {\n  mut number «§» = 0\n  § = § + 1\n  return §\n}\n", ["Count", "count"]),
    declared("variable", LR, "function void f(List<number> l) { for (number «§» of l) { log.info(§) } }\n", ["Item", "item"]),
    declared("variable", COMPONENT, "component A(List<number> l) { <ul>@for (number «§» of l; key §) { <li>@{§}</li> }</ul> }\n", ["Item", "item"]),
    declared("variable", COMPONENT, "component A() {\n  ref dom.HTMLInputElement? «§»\n  <p ref=@{§}>a</p>\n}\n", ["Box", "box"]),
    declared("variable", COMPONENT, "component A() {\n  mount number «§» = 1\n  <button on:click=@{() => log.info(§)}>a</button>\n}\n", ["Chart", "chart"]),
    declared("variable", STORE, "store Cart {\n  mut number «§» = 0\n  function void add() { § = § + 1 }\n}\n", ["Count", "count"]),
    declared("variable", "app.config.lr", "config {\n  env { string «§» }\n  destinations { a: Destination { url: env.§ } }\n}\n", ["RatesUrl", "ratesUrl"]),
    declared("field", LR, "record R { string «§» }\nfunction R f(R r) { return R { §: r.§ } }\n", ["Title", "title"]),
    declared("field", "recipes.content.lr", "collection Recipe from \"recipes/*.md\" { string «§» }\nfunction string f(Recipe r) { return r.§ }\n", ["Title", "title"]),
    declared("field", LR, "union Shape = Circle(number «§») | Square\nfunction Shape f() { return Circle(§: 1) }\n", ["Radius", "radius"]),
    declared("parameter", LR, "function number f(number «§», number b = §) { return § + b }\n", ["Count", "count"]),
    declared("parameter", COMPONENT, "component A(string «§») { <p title=\"@{§}\">@{§}</p> }\n", ["Label", "label"]),
    declared("parameter", LR, "function List<number> f(List<number> l) { return l.map((number «§») => § + 1) }\n", ["Item", "item"]),
    declared("parameter", DATABASE, "tag Todos(string «§»)\n@reads(Todos(§: \"a\"))\nfunction number all() { return 1 }\n", ["Owner", "owner"]),
    declared("cookie", SERVER, "cookie string? «§»\nfunction string? f() { return §.get() }\n", ["Visitor", "visitor"]),
    declared("metric", SERVER, "metric Counter «§»\nfunction void f() { §.add(1) }\n", ["Signups", "signups"]),
];

fn wrong_letter(code: Code, letter: &str, line: &Declared) -> Expected {
    error(
        code,
        &format!("{} names start with {letter} letter", line.kind),
        &format!("Rename `{}` to `{}`.", line.wrong, line.right),
    )
}

/// Asserts that each line of `table`, in the form `of` gives it, has the errors beside it.
#[track_caller]
fn assert_lines<'a>(
    table: impl Iterator<Item = &'a Declared>,
    of: impl Fn(&Declared) -> (String, Vec<Expected>),
) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for line in table {
        all += 1;
        let (file, errors) = of(line);
        let (found, expected) = compare(&[(line.path, &file)], &errors);
        if found != expected {
            wrong.push(format!(
                "{file}\n  expected {expected:?}\n  found    {found:?}"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {all}:\n{}",
        wrong.len(),
        wrong.join("\n\n")
    );
}

#[test]
fn a_lowercase_name_that_must_be_uppercase_is_one_error_where_its_declared() {
    assert_lines(UPPERCASE.iter(), |line| {
        let file = line.file.replace('§', line.wrong);
        (file, vec![wrong_letter(Code::S177, "an uppercase", line)])
    });
}

#[test]
fn an_uppercase_name_that_must_be_lowercase_is_one_error_where_its_declared() {
    assert_lines(LOWERCASE.iter(), |line| {
        let file = line.file.replace('§', line.wrong);
        (file, vec![wrong_letter(Code::S106, "a lowercase", line)])
    });
}

#[test]
fn a_name_renamed_as_its_error_says_has_no_error() {
    assert_lines(UPPERCASE.iter().chain(LOWERCASE), |line| {
        let file = line.file.replace(['«', '»'], "").replace('§', line.right);
        (file, Vec::new())
    });
}

/// The error is in the file that declares the name, and an import of it gives none.
#[test]
fn a_misnamed_declaration_of_another_file_is_reported_there_alone() {
    let line = |kind, wrong, right| declared(kind, LR, "", [wrong, right]);
    assert_errors(
        &[
            (
                "lib/b.lr",
                concat!(
                    "export record «todo» { string id }\n",
                    "export union Shape = «circle» | Square\n",
                    "export function number «Total»() { return 1 }\n",
                    "export number «MAX_SIZE» = 3\n",
                ),
            ),
            (
                LR,
                concat!(
                    "import { todo, Shape, Total, MAX_SIZE } from \"./b\"\n",
                    "import * as b from \"./b\"\n",
                    "function number f(List<todo> l) { return Total() + b.Total() + MAX_SIZE }\n",
                    "function List<Shape> g() { return [circle, Square] }\n",
                ),
            ),
        ],
        &[
            wrong_letter(Code::S177, "an uppercase", &line("record", "todo", "Todo")),
            wrong_letter(
                Code::S177,
                "an uppercase",
                &line("case", "circle", "Circle"),
            ),
            wrong_letter(
                Code::S106,
                "a lowercase",
                &line("function", "Total", "total"),
            ),
            wrong_letter(
                Code::S106,
                "a lowercase",
                &line("constant", "MAX_SIZE", "maxSize"),
            ),
        ],
    );
}

/// A letter outside a to z makes it no name at all, and that's the one thing to say about it.
#[test]
fn a_declared_name_with_a_letter_outside_a_to_z_is_one_error() {
    for (file, name) in [
        ("record «größe» { string id }\n", "größe"),
        ("record «écran» { string id }\n", "écran"),
        ("union Shape = «cercleÉ» | Square\n", "cercleÉ"),
        ("function number «Größe»() { return 1 }\n", "Größe"),
        ("number «École» = 1\n", "École"),
        ("function void f(number «Größe») { }\n", "Größe"),
    ] {
        println!("{file}");
        let expected = error(
            Code::S013,
            &format!("`{name}` isn't a name: a name's letters are a to z and A to Z"),
            "Rename it with the letters a to z and A to Z.",
        );
        assert_errors(&[(LR, file)], &[expected]);
    }
}

/// "A member of a union that is a type is named by its type, so its name is lowercase when the
/// type's is" (rule 6).
#[test]
fn a_primitive_type_as_a_unions_member_keeps_its_lowercase_name() {
    assert_no_errors(&[(
        LR,
        concat!(
            "record User { string id }\n",
            "union Width = number | Auto\n",
            "union Any = string | boolean | type User | Other\n",
        ),
    )]);
}

/// "Or `_`" (rule 5).
#[test]
fn a_name_that_must_be_lowercase_may_start_with_an_underscore() {
    assert_no_errors(&[(
        LR,
        concat!(
            "number _most = 3\n",
            "function number _f(number _a) { return _a + _most }\n",
        ),
    )]);
}

/// "Two kinds of name keep the spelling they come with: a name from a package, and a destination's
/// name used as a tag, like `@writes(stripe)`, which the config file declares" (rule 7).
#[test]
fn a_name_from_a_package_and_a_destinations_name_as_a_tag_keep_their_spelling() {
    assert_no_errors(&[
        (
            "app.config.lr",
            "config { destinations { stripe: Destination { url: \"https://a.example\" } } }\n",
        ),
        (
            SERVER,
            concat!(
                "import { Router, MAX_AGE, \"file_info\" as FileInfo } from \"some-package\"\n",
                "import * as lib from \"some-package\"\n",
                "@writes(stripe)\n",
                "function void f(FileInfo i) { log.info(Router(1), lib.Router(MAX_AGE), i) }\n",
            ),
        ),
    ]);
}

/// The error at the name of `line`, by the first letter it has.
fn its_error(line: &Declared) -> Expected {
    if line
        .wrong
        .trim_start_matches('_')
        .starts_with(|c: char| c.is_ascii_uppercase())
    {
        wrong_letter(Code::S106, "a lowercase", line)
    } else {
        wrong_letter(Code::S177, "an uppercase", line)
    }
}

/// `<Card />` beside `component card`: the use is right already, so the declaration has the one
/// error.
#[test]
fn a_use_with_the_right_first_letter_beside_a_wrong_declaration_has_no_error() {
    assert_lines(UPPERCASE.iter().chain(LOWERCASE), |line| {
        let declaration = format!("«{}»", line.wrong);
        let file = line.file.replacen("«§»", &declaration, 1);
        (file.replace('§', line.right), vec![its_error(line)])
    });
}
