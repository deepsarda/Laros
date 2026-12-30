//! "A name with the wrong first letter is one error, where it's declared, and it's still declared:
//! its uses as a type, a call, a case or a tag's name give no error of their own" (Language
//! specification → Lexical structure → Names, rule 7). Rules 4 and 5 say which names start with an
//! uppercase letter and which with a lowercase one, and each kind they list is a line of a table here.
//!
//! Each line is a small project that declares the name and uses it. With the wrong name it has the
//! one error, whose advice is the right name, and with the right one in its place it has none. The quick fix
//! writes the right name, but for the kinds whose uses only types tell.
//!
//! Where nothing declares the name, its uses are errors, or no error would say nothing about the
//! declaration. A capitalized value may be a case, which waits for its type, so in the lines it's
//! read before a `.`, or is a name of JavaScript's, like `Date`.

use laros_db::shown_diagnostics;
use laros_diagnostics::Code;
use laros_diagnostics::messages::S013;
use laros_diagnostics::words::Place;

use crate::edits::with_changes;
use crate::{
    Expected, assert_errors, assert_no_errors, assert_reported, compare, error, fp, of_word,
    project, wrong_letter,
};

/// A project that declares a name and uses it.
struct Declared {
    /// What the message calls a declaration of this kind.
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
/// The one kind of file that takes a store and a component.
const TEST: &str = "lib/a.test.lr";

/// "These names must start with an uppercase letter" (rule 4).
#[rustfmt::skip]
const UPPERCASE: &[Declared] = &[
    declared("a record", LR, "record «§» { string id }\nfunction List<§> all(§ one) { return [one] }\n", ["task", "Task"]),
    declared("a record", LR, "record «§» { string id }\nfunction string f(§ one) { return one.id }\n", ["todo_item", "Todo_item"]),
    declared("a record", LR, "record «§» { string id }\nfunction string f(§ one) { return one.id }\n", ["_todo", "Todo"]),
    declared("a union", LR, "union «§» = Open | Shut\nfunction § same(§ s) { return s }\n", ["state", "State"]),
    declared("a newtype", LR, "newtype «§»(string)\nfunction § make(§? e) { return e ?? §(\"a\") }\n", ["email", "Email"]),
    declared("an interface", LR, "interface «§» { function string label() }\nrecord R { string s }\nimpl § for R { function string label() { return self.s } }\n", ["labeled", "Labeled"]),
    declared("a collection", "recipes.content.lr", "collection «§» from \"recipes/*.md\" { string title }\nfunction List<§> all() { return content.§.all() }\n", ["recipe", "Recipe"]),
    declared("a type parameter", LR, "function § first<«§»>(List<§> items, § other) { return items.first() ?? other }\n", ["u", "U"]),
    declared("a type parameter", LR, "record Box<«§»> { § value; List<§> more }\n", ["item", "Item"]),
    declared("a type parameter", LR, "union Maybe<«§»> = Some(§ value) | Nope\n", ["u", "U"]),
    declared("a type parameter", LR, "function number f() {\n  function § g<«§»>(§ a) { return a }\n  return g(1)\n}\n", ["u", "U"]),
    declared("a type parameter", COMPONENT, "component A<«§»>(List<§> l) { <p>a</p> }\n", ["u", "U"]),
    declared("a case", LR, "union Shape = «§» | Square\nfunction Shape make() { return § }\n", ["date", "Date"]),
    declared("a case", LR, "union Shape = «§»(number r) | Square\nfunction Shape make() { return §(2) }\n", ["error", "Error"]),
    declared("a case", LR, "union Shape = Square | Round | «§»\nfunction Shape make() { return Shape.§ }\n", ["circle", "Circle"]),
    declared("a component", COMPONENT, "component «§»() { <p>a</p> }\ncomponent B() { <div><§ /></div> }\n", ["card", "Card"]),
    declared("a page", "routes/page.lr", "page «§»() { <p>a</p> }\n", ["home", "Home"]),
    declared("a layout", "routes/layout.lr", "layout «§»(Markup children) { <main>@{children}</main> }\n", ["frame", "Frame"]),
    declared("a store", TEST, "store «§» { mut number count = 0 }\ncomponent A() uses § { <p>@{§.count}</p> }\n", ["cart", "Cart"]),
    declared("a tag", DATABASE, "tag «§»(string owner)\n@reads(§(owner: owner))\nfunction number all(string owner) { return 1 }\n", ["todos", "Todos"]),
    declared("a theme", "tokens.lr", "tokens { color { text: \"#000\" } }\ntheme «§» { color { text: \"#fff\" } }\n", ["dark", "Dark"]),
];

/// "Every other name must start with a lowercase letter or `_`" (rule 5).
#[rustfmt::skip]
const LOWERCASE: &[Declared] = &[
    declared("a function", LR, "function number «§»(number n) { return n }\nfunction number twice() { return §(1) + §(2) }\n", ["Date", "date"]),
    declared("a function", SERVER, "expose function number «§»() { return 1 }\nfunction number twice() { return §() * 2 }\n", ["Date", "date"]),
    declared("a function", LR, "function number f() {\n  function number «§»() { return 1 }\n  return §()\n}\n", ["Date", "date"]),
    declared("a function", STORE, "store Cart {\n  function number «§»() { return 1 }\n  function number twice() { return §() * 2 }\n}\n", ["Date", "date"]),
    declared("a function", LR, "record R { string s }\nimpl R { function string «§»() { return self.s } }\nfunction string f(R r) { return r.§() }\n", ["Label", "label"]),
    declared("a function", LR, "interface I { function string «§»() }\n", ["Label", "label"]),
    declared("a variable", LR, "number «§» = 3\nfunction string f() { return §.toString() }\n", ["MAX_SIZE", "maxSize"]),
    declared("a variable", LR, "string «§» = \"a\"\nfunction string f() { return §.trim() }\n", ["URLBase", "urlBase"]),
    declared("a variable", LR, "function string f() {\n  number «§» = 3\n  return §.toString() + §.toString()\n}\n", ["Limit", "limit"]),
    declared("a variable", LR, "function number f() {\n  mut number «§» = 0\n  § = § + 1\n  return §\n}\n", ["Date", "date"]),
    declared("a variable", LR, "function void f(List<number> l) { for (number «§» of l) { log.info(§.toString()) } }\n", ["Item", "item"]),
    declared("a variable", COMPONENT, "component A(List<number> l) { <ul>@for (number «§» of l; key §.toString()) { <li>@{§.toString()}</li> }</ul> }\n", ["Item", "item"]),
    declared("a variable", COMPONENT, "component A() {\n  ref dom.HTMLInputElement? «§»\n  <p ref=@{§}>a</p>\n}\n", ["Object", "object"]),
    declared("a variable", COMPONENT, "component A() {\n  mount number «§» = 1\n  <button on:click=@{() => log.info(§.toString())}>a</button>\n}\n", ["Chart", "chart"]),
    declared("a variable", STORE, "store Cart {\n  mut number «§» = 0\n  function void add() { § = § + 1 }\n}\n", ["Date", "date"]),
    declared("a variable", "app.config.lr", "config {\n  env { @masked string «§» }\n  storage: Redis(env.§)\n}\n", ["CacheUrl", "cacheUrl"]),
    declared("a variable", LR, "record User { string name }\nfunction string f(User? user) {\n  return match (user) {\n    null => \"none\"\n    User «§» => §.name\n  }\n}\n", ["Name", "name"]),
    declared("a variable", COMPONENT, "component A() {\n  <Boundary><p>a</p>@catch («§», ctx) { match (§) { App(NotFound) => <p>b</p>; _ => <p>c</p> } }</Boundary>\n}\n", ["Err", "err"]),
    declared("a variable", COMPONENT, "component A() {\n  <Boundary><p>a</p>@catch (err, «§») { <button on:click=@{() => §.retry()}>@{§.errorId}</button> }</Boundary>\n}\n", ["Ctx", "ctx"]),
    declared("a field", LR, "record R { string «§» }\nfunction R f(R r) { return R { §: r.§ } }\n", ["Title", "title"]),
    declared("a field", "recipes.content.lr", "collection Recipe from \"recipes/*.md\" { string «§» }\nfunction string f(Recipe r) { return r.§ }\n", ["Title", "title"]),
    declared("a field", LR, "union Shape = Circle(number «§») | Square\nfunction Shape f() { return Circle(§: 1) }\n", ["Radius", "radius"]),
    declared("a parameter", LR, "function string f(number «§», string b = §.toString()) { return §.toString() + b }\n", ["Count", "count"]),
    declared("a parameter", COMPONENT, "component A(string «§») { <p title=\"@{§.trim()}\">@{§.trim()}</p> }\n", ["Label", "label"]),
    declared("a parameter", LR, "function List<string> f(List<number> l) { return l.map((number «§») => §.toString()) }\n", ["Item", "item"]),
    declared("a parameter", DATABASE, "tag Todos(string «§»)\n@reads(Todos(§: \"a\"))\nfunction number all() { return 1 }\n", ["Owner", "owner"]),
    declared("a cookie", SERVER, "cookie string? «§»\nfunction string? f() { return §.get() }\n", ["Visitor", "visitor"]),
    declared("a metric", SERVER, "metric Counter<void> «§»\nfunction void f() { §.add(1) }\n", ["Signups", "signups"]),
];

/// The error of `line`, whose quick fix writes the right name, but for the kinds whose uses only types tell and
/// the config's `env`.
fn its_error(line: &Declared) -> Expected {
    let error = wrong_letter(line.kind, line.right);
    let has_none = ["a field", "a case", "a type parameter"].contains(&line.kind);
    if has_none || line.file.contains("env.") {
        error
    } else {
        error.rewritten_as(line.right)
    }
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
        (file, vec![its_error(line)])
    });
}

#[test]
fn an_uppercase_name_that_must_be_lowercase_is_one_error_where_its_declared() {
    assert_lines(LOWERCASE.iter(), |line| {
        let file = line.file.replace('§', line.wrong);
        (file, vec![its_error(line)])
    });
}

#[test]
fn a_name_renamed_as_its_error_says_has_no_error() {
    assert_lines(UPPERCASE.iter().chain(LOWERCASE), |line| {
        let file = line.file.replace(['«', '»'], "").replace('§', line.right);
        (file, Vec::new())
    });
}

/// Whether the use of a name between `before` and `after` has no error of its own where nothing
/// declares it.
fn is_silent(before: &str, name: &str, after: &str) -> bool {
    // A member of a value or a union, or an argument's name, waits for a type.
    before.ends_with("r.")
        || before.ends_with("Shape.")
        || after.starts_with(": ")
        // `Email("a")` may be a case.
        || name == "Email" && after.starts_with('(')
        // `match (Err)` may be a case too.
        || name == "Err" && before.ends_with("match (")
        // The error where `date` gets a value says how to make it. `Date` is JavaScript's.
        || name == "date" && before.contains(" § = ")
        // `<card />` is an element of the page.
        || name == "card" && after.starts_with(" />")
}

/// So the lines above say that the declaration counts.
#[test]
fn a_use_of_a_name_that_nothing_declares_is_an_error() {
    let mut all = 0;
    let uppercase = UPPERCASE.iter().map(|line| (line, "Other"));
    let lowercase = LOWERCASE.iter().map(|line| (line, "other"));
    for (line, declared) in uppercase.chain(lowercase) {
        for name in [line.wrong, line.right] {
            let file = line.file.replacen("«§»", declared, 1);
            let uses = file.match_indices('§').filter(|(at, sign)| {
                let (before, after) = (&file[..*at], &file[at + sign.len()..]);
                !is_silent(before, name, after)
            });
            // A single letter that's no type is told once in a function's head.
            let is_one_capital = matches!(name.as_bytes(), [b'A'..=b'Z']);
            let most = if is_one_capital { 1 } else { usize::MAX };
            let uses = uses.count().min(most);
            all += uses;
            assert_reported(&[(line.path, &file.replace('§', name))], name, uses);
        }
    }
    assert!(
        all > 2 * UPPERCASE.len() + 2 * LOWERCASE.len(),
        "{all} uses"
    );
}

/// The error is in the file that declares the name, and an import of it gives none.
#[test]
fn a_misnamed_declaration_of_another_file_is_reported_there_alone() {
    assert_errors(
        &[
            (
                "lib/b.lr",
                concat!(
                    "record «todo» { string id }\n",
                    "union Shape = «circle» | Square\n",
                    "function number «Total»() { return 1 }\n",
                    "number «MAX_SIZE» = 3\n",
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
            wrong_letter("a record", "Todo").rewritten_as("Todo"),
            wrong_letter("a case", "Circle"),
            wrong_letter("a function", "total").rewritten_as("total"),
            wrong_letter("a variable", "maxSize").rewritten_as("maxSize"),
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
        let expected = error(S013::OtherLetters { found: name });
        assert_errors(&[(LR, file)], &[expected]);
    }
}

/// Next.js answers requests by a function's name, so `GET` in a `route.server.lr` has the row that says what
/// answers them here. In any other file, and as another kind of name, only its first letter is wrong.
#[test]
fn a_functions_name_that_is_a_method_of_http_has_its_row_in_a_route_alone() {
    const ROUTE: &str = "routes/api/health/route.server.lr";
    let function = "export function Response «GET»(Request request) { return Response(200) }\n";
    let row = || of_word("GET", Place::Declaration);
    let letter = |kind| wrong_letter(kind, "get").rewritten_as("get");
    for (path, file, expected) in [
        (ROUTE, function, row()),
        ("lib/health.server.lr", function, letter("a function")),
        (ROUTE, "number «GET» = 1\n", letter("a variable")),
        (
            ROUTE,
            "function void go(number «GET») { log.info(GET) }\n",
            letter("a parameter"),
        ),
    ] {
        println!("{path}: {file}");
        assert_errors(&[(path, file)], &[expected]);
    }
}

/// Only a component goes in a tag, and `<card>` would be one of HTML.
#[test]
fn laros_fix_leaves_a_tag_alone_that_is_called_like_a_function_it_renames() {
    let file = |name: &str| {
        format!("function void {name}() {{ }}\ncomponent A() {{ <div><Card>hi</Card></div> }}\n")
    };
    let wrong = file("Card");
    let (db, _) = project(&[(COMPONENT, &wrong)]);
    let shown = shown_diagnostics(&db, db.laros_file(&fp(COMPONENT)).expect("a Laros file"));
    let [error] = &shown[..] else {
        panic!("one error is wanted, not {shown:?}");
    };
    assert_eq!(error.code(), Code::S106);
    let edit = error.edit.as_ref().expect("an edit");
    assert_eq!(
        with_changes(&db, &edit.changes, COMPONENT, &wrong),
        file("card")
    );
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

/// `<Card />` beside `component card`: the use is right already, so the declaration has the one error.
#[test]
fn a_component_used_by_the_name_its_to_have_has_no_error_there() {
    let components = UPPERCASE.iter().filter(|line| line.kind == "a component");
    assert_lines(components, |line| {
        let declaration = format!("«{}»", line.wrong);
        let file = line.file.replacen("«§»", &declaration, 1);
        (file.replace('§', line.right), vec![its_error(line)])
    });
}
