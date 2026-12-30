//! Where another file has the name and says nothing about the one here: that one means something already, or the
//! other can't stand there, or is there for its own file alone. Then the error is what it is without that file,
//! and a correct program has none.

use super::Missing::{Name, Type};
use super::{PAGE, PART, Row, SERVER, SHOP, shown_in};
use crate::{assert_no_errors, project};

const CART: (&str, &str) = (SHOP, "function number cart() { return 1 }\n");

#[test]
fn a_name_that_means_something_here_has_no_error_whatever_other_files_share() {
    for used in [
        // The file's own, above and below.
        "number cart = 2\nfunction number f() { return cart }\n",
        "function number f() { return cart() }\nfunction number cart() { return 2 }\n",
        "import { cart } from \"./shop\"\nfunction number f() { return cart() }\n",
        "import { other as cart } from \"./b\"\nfunction number f() { return cart }\n",
        // A name of the body's.
        "function number f(number cart) { return cart }\n",
        "function number f() {\n  number cart = 2\n  return cart\n}\n",
        "function void f(List<number> all) { for (number cart of all) { log.info(cart) } }\n",
        "function void f() { log.info((number cart) => cart + 1) }\n",
        "function void f() {\n  function number cart() { return 2 }\n  log.info(cart())\n}\n",
        // A name that's no name in scope.
        "record R { number cart }\nfunction number f(R r) { return r.cart }\n",
        "function number g(number cart) { return cart }\nfunction number f() { return g(cart: 1) }\n",
        "record R { number cart }\nfunction R f() { return R { cart: 1 } }\n",
        "function string f() { return \"cart\" }\n",
    ] {
        let other = ("lib/b.lr", "number other = 2\n");
        assert_no_errors(&[CART, other, ("lib/a.lr", used)]);
    }
}

#[test]
fn a_type_parameter_and_a_name_of_laros_have_no_error_beside_another_files_of_the_same_name() {
    let shared = "record T { string id }\nfunction number format(number n) { return n }\n";
    for used in [
        "function T f<T>(T x) { return x }\n",
        "record Pair<T> { T a; T b }\n",
        "function string f(Date d) { return format.date(d) }\n",
    ] {
        let used = used.replace("Date d", "PlainDate d");
        assert_no_errors(&[(SHOP, shared), ("lib/a.lr", &used)]);
    }
}

/// A capitalized name may be the case of a union that this file never names, which only its type tells.
#[test]
fn a_capitalized_value_waits_for_its_type_beside_another_files_of_the_same_name() {
    let shared = "newtype CartId(string)\nrecord Late { number n }\n";
    for used in [
        "function void f() { log.info(CartId(\"a\")) }\n",
        "function void f(string s) { log.info(s is Late) }\n",
        "function number f(string s) { return match (s) { Late => 1; _ => 2 } }\n",
    ] {
        assert_no_errors(&[(SHOP, shared), ("lib/a.lr", used)]);
    }
}

/// Asserts for each row that the use has one error at its mark, the same one with the other file as without.
#[track_caller]
fn assert_says_nothing_of_the_file(rows: &[Row<'_>]) {
    for &(_, name, other, used) in rows {
        let (db, marks) = project(&[used]);
        let (_, _, mark) = &marks[0];
        let alone = shown_in(&db, &[used]);
        let [(_, at, said)] = &alone[..] else {
            panic!("{used:?} has {alone:?}");
        };
        assert_eq!(at.as_ref(), Some(mark), "{used:?}");
        assert!(said.contains(&format!("`{name}`")), "{said}");
        let both = [other, used];
        assert_eq!(shown_in(&project(&both).0, &both), alone, "{both:?}");
    }
}

/// "A private value of a `db/` file, and what a test's file declares, are left out". A cookie and a metric
/// belong in a server file, which shares neither.
#[test]
fn what_is_there_for_its_own_file_alone_is_not_told() {
    let total = "function number total() { return 1 }\n";
    let use_total = "function number f() { return «total»() }\n";
    let use_limit = "function number f() { return «limit» }\n";
    let use_limit_in_db = "@reads()\nfunction number f() { return «limit» }\n";
    let server = "lib/a.server.lr";
    assert_says_nothing_of_the_file(&[
        (
            Name,
            "total",
            ("lib/shop.test.lr", total),
            ("lib/a.lr", use_total),
        ),
        (
            Name,
            "total",
            ("lib/shop.test.lr", total),
            ("lib/a.test.lr", use_total),
        ),
        (
            Name,
            "limit",
            ("db/shop.lr", "number limit = 5\n"),
            (server, use_limit),
        ),
        (
            Name,
            "limit",
            ("db/shop.lr", "number limit = 5\n"),
            ("db/a.lr", use_limit_in_db),
        ),
        (
            Name,
            "lastShop",
            (SERVER, "cookie string lastShop\n"),
            (server, "function void f() { log.info(«lastShop».value) }\n"),
        ),
        (
            Name,
            "signups",
            (SERVER, "metric Counter<void> signups\n"),
            (server, "function void f() { «signups».add(1) }\n"),
        ),
    ]);
}

/// "It holds database calls only": besides its packages, a file of `db/` may use "other `db/` functions, Node
/// modules, `log` and `env`". So it calls no server function, whichever word shares that one.
#[test]
fn a_function_of_the_server_or_the_browser_is_not_told_to_a_database_file() {
    let used = (
        "db/a.lr",
        "@reads()\nfunction number f() { return «total»() }\n",
    );
    let shared = ["@public expose", "export"]
        .map(|words| format!("{words} function number total() {{ return 1 }}\n"));
    for shared in &shared {
        for path in [SERVER, "routes/shop/route.server.lr"] {
            assert_says_nothing_of_the_file(&[(Name, "total", (path, shared), used)]);
        }
    }
    for path in ["lib/shop.client.lr", "lib/shop.worker.lr"] {
        assert_says_nothing_of_the_file(&[(Name, "total", (path, &shared[1]), used)]);
    }
}

/// The paths of a page are made at build, so the function may be one that a server file `export`s (Language
/// specification → Modules → What a module shares, rule 4). It needs no function around it on the server, as
/// another call from a page does.
#[test]
fn a_function_that_makes_the_paths_of_a_page_is_not_told_as_one_to_call_on_the_server() {
    let articles = (
        "lib/articles.server.lr",
        "export function List<Link> articlePaths() { return [] }\n",
    );
    let page = (
        "routes/articles/[slug]/page.lr",
        "@shared(paths: «articlePaths»())\npage Article(string slug) { <p>@{slug}</p> }\n",
    );
    assert_says_nothing_of_the_file(&[(Name, "articlePaths", articles, page)]);
}

#[test]
fn a_page_or_a_layout_is_told_to_tests_alone() {
    let layout = (
        "routes/layout.lr",
        "layout Frame(Markup children) { <main>@{children}</main> }\n",
    );
    assert_says_nothing_of_the_file(&[
        (
            Name,
            "Home",
            (PAGE, "page Home() { <p>a</p> }\n"),
            (PART, "component Basket() { <«Home» /> }\n"),
        ),
        (
            Name,
            "Frame",
            layout,
            (PART, "component Basket() { <«Frame» /> }\n"),
        ),
    ]);
}

/// A function is no type. And where a body of this file has the right spelling, the import of that would lead to
/// the next error.
#[test]
fn a_name_in_another_letter_case_that_cannot_stand_there_is_not_told() {
    let user = "function number f() { return «cart»() }\n";
    let taken = format!("function number g(number carT) {{ return carT }}\n{user}");
    let of_type = "function void f(«Cart» c) { log.info(c) }\n";
    assert_says_nothing_of_the_file(&[
        (
            Name,
            "cart",
            (SHOP, "function number carT() { return 1 }\n"),
            ("lib/a.lr", &taken),
        ),
        (Type, "Cart", CART, ("lib/a.lr", of_type)),
    ]);
}

#[test]
fn a_declaration_that_cannot_stand_there_is_not_told() {
    let component = (
        "components/cart.component.lr",
        "component Cart() { <p>a</p> }\n",
    );
    let of_type = ("lib/a.lr", "function void f(«Cart» c) { log.info(c) }\n");
    let of_tag = (PAGE, "page Home() { <«Cart» /> }\n");
    assert_says_nothing_of_the_file(&[
        (Type, "Cart", component, of_type),
        (Name, "Cart", (SHOP, "record Cart { string id }\n"), of_tag),
    ]);
}

/// "An import can't be changed", so importing the name would only lead to the next error.
#[test]
fn a_name_that_is_set_is_not_told_as_one_to_import() {
    let width = (SHOP, "number width = 1\n");
    assert_says_nothing_of_the_file(&[
        (
            Name,
            "width",
            width,
            ("lib/a.lr", "function void f() { «width» = 5 }\n"),
        ),
        (
            Name,
            "width",
            width,
            ("lib/a.lr", "function void f() { «width» += 5 }\n"),
        ),
        (
            Name,
            "width",
            width,
            (
                PART,
                "component Basket() { <b on:click=@{() => { «width» = 5 }}>a</b> }\n",
            ),
        ),
    ]);
}

/// Only Laros files are looked through. A binding file is imported by its own path.
#[test]
fn a_name_in_a_file_that_is_not_laros_is_not_told() {
    let user = ("lib/a.lr", "function number f() { return «cart»() }\n");
    let code = "export function cart(): number { return 1 }\n";
    let laros = "function number cart() { return 1 }\n";
    assert_says_nothing_of_the_file(&[
        (Name, "cart", ("bindings/cart.ts", code), user),
        (Name, "cart", ("node_modules/shop/cart.lr", laros), user),
        (Name, "cart", (".hidden/cart.lr", laros), user),
    ]);
}

/// The name may be the one that a broken import was to bring in, which has its own error.
#[test]
fn a_name_that_a_broken_import_brings_in_has_that_error_alone() {
    let files = |user: &'static str| [CART, ("lib/a.lr", user)];
    for user in [
        "import { cart } from \"./nope\"\nfunction number f() { return cart() }\n",
        "import cart from \"./shop\"\nfunction number f() { return cart() }\n",
    ] {
        let files = files(user);
        let found = super::shown_in(&super::project(&files).0, &files);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(!found[0].2.contains("To use the one"), "{found:?}");
        assert!(
            user[..user.find('\n').expect("a line")].len()
                >= found[0].1.clone().expect("a place").end as usize
        );
    }
}

/// "Nothing else can be mocked" than an `expose`d function (Language specification → Statements → Statements
/// in a test, rule 5), and which one is meant isn't looked for in other files.
#[test]
fn a_mock_is_told_no_function_of_another_file() {
    let test = ("lib/a.test.lr", "test \"a\" { «mock total => 2» }\n");
    assert_says_nothing_of_the_file(&[
        (
            Name,
            "total",
            (SHOP, "function number total() { return 1 }\n"),
            test,
        ),
        (
            Name,
            "total",
            (SERVER, "export function number total() { return 1 }\n"),
            test,
        ),
        (
            Name,
            "total",
            (
                SERVER,
                "@public expose function number total() { return 1 }\n",
            ),
            test,
        ),
    ]);
}
