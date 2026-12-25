//! Where another file has the name and an import of it would be wrong advice: the name means something here
//! already, or that file's can't be imported or can't stand there. Then the error is what it is without that
//! file, and a correct program has none.

use super::Missing::{Name, Type};
use super::{PAGE, PART, Row, SERVER, SHOP, assert_shown};
use crate::assert_no_errors;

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

/// Asserts for each row that the use has the error that it has without the other file.
#[track_caller]
fn assert_says_nothing_of_the_file(rows: &[Row<'_>]) {
    for &(missing, name, other, used) in rows {
        let plain = [missing.plain(name)];
        assert_shown(&[used], &plain);
        assert_shown(&[other, used], &plain);
    }
}

#[test]
fn a_name_that_its_file_keeps_is_not_told_as_one_to_import() {
    let total = "function number total() { return 1 }\n";
    let use_total = ("lib/a.lr", "function number f() { return «total»() }\n");
    let part = (PART, "component Basket() { <p>@{«total»()}</p> }\n");
    assert_says_nothing_of_the_file(&[
        (
            Name,
            "total",
            (SERVER, total),
            ("lib/a.server.lr", use_total.1),
        ),
        (Name, "total", (SERVER, total), part),
        (Name, "total", ("lib/shop.client.lr", total), part),
        (Name, "total", ("lib/shop.worker.lr", total), part),
        (
            Name,
            "total",
            (
                PAGE,
                "page Home() { <p>a</p> }\nfunction number total() { return 1 }\n",
            ),
            part,
        ),
        (Name, "total", ("lib/shop.test.lr", total), use_total),
        // A cookie and a metric belong in a server file, which shares neither.
        (
            Name,
            "lastShop",
            (SERVER, "cookie string lastShop\n"),
            (
                "lib/a.server.lr",
                "function void f() { log.info(«lastShop».value) }\n",
            ),
        ),
        (
            Name,
            "signups",
            (SERVER, "metric Counter signups\n"),
            (
                "lib/a.server.lr",
                "function void f() { «signups».add(1) }\n",
            ),
        ),
        // Reached as `db.shop.total`, by server code alone.
        (
            Name,
            "total",
            ("db/shop.lr", total),
            ("lib/a.server.lr", use_total.1),
        ),
        (Name, "total", ("db/shop.lr", total), part),
        (
            Name,
            "total",
            ("db/shop.lr", total),
            ("db/a.lr", use_total.1),
        ),
    ]);
}

/// "Its `export`ed functions, from anywhere: only server code may call them."
#[test]
fn a_function_that_only_server_code_calls_is_not_told_to_the_browsers() {
    let exported = (SERVER, "export function number total() { return 1 }\n");
    assert_says_nothing_of_the_file(&[
        (
            Name,
            "total",
            exported,
            (PART, "component Basket() { <p>@{«total»()}</p> }\n"),
        ),
        (
            Name,
            "total",
            exported,
            (PAGE, "page Home() { <p>@{«total»()}</p> }\n"),
        ),
        (
            Name,
            "total",
            exported,
            (
                "lib/a.client.lr",
                "export function number f() { return «total»() }\n",
            ),
        ),
        (
            Name,
            "total",
            exported,
            ("lib/a.store.lr", "store S { mut number n = «total»() }\n"),
        ),
    ]);
}

/// "It holds database calls only": besides its packages, a file of `db/` may use "other `db/` functions, Node
/// modules, `log` and `env`". So it calls no server function, whichever word shares that one.
#[test]
fn a_server_function_is_not_told_to_a_database_file() {
    let used = ("db/a.lr", "function number f() { return «total»() }\n");
    let shared =
        ["expose", "export"].map(|word| format!("{word} function number total() {{ return 1 }}\n"));
    for shared in &shared {
        for path in [SERVER, "routes/shop/route.server.lr"] {
            assert_says_nothing_of_the_file(&[(Name, "total", (path, shared), used)]);
        }
    }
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
            (PART, "component Basket() { «<Home />» }\n"),
        ),
        (
            Name,
            "Frame",
            layout,
            (PART, "component Basket() { «<Frame />» }\n"),
        ),
    ]);
}

#[test]
fn a_name_in_another_letter_case_is_not_told_as_one_to_import() {
    let user = "function number f() { return «cart»() }\n";
    for other in [
        "function number carT() { return 1 }\n",
        "record Cart { string id }\n",
    ] {
        let shown = [Name.plain("cart")];
        let files = [(SHOP, other), ("lib/a.lr", user)];
        let of_the_user = crate::compare(&[files[1]], &shown).0;
        let (db, _) = super::project(&files);
        let found = super::shown_in(&db, &files);
        let found: Vec<_> = found
            .into_iter()
            .filter(|(path, ..)| path == "lib/a.lr")
            .collect();
        assert_eq!(found, of_the_user, "{other}");
    }
    let of_type = ("lib/a.lr", "function void f(«Cart» c) { log.info(c) }\n");
    assert_says_nothing_of_the_file(&[(Type, "Cart", CART, of_type)]);
}

#[test]
fn a_declaration_that_cannot_stand_there_is_not_told() {
    let component = (
        "components/cart.component.lr",
        "component Cart() { <p>a</p> }\n",
    );
    let of_type = ("lib/a.lr", "function void f(«Cart» c) { log.info(c) }\n");
    let of_tag = (PAGE, "page Home() { «<Cart />» }\n");
    assert_says_nothing_of_the_file(&[
        (Type, "Cart", component, of_type),
        (Name, "Cart", (SHOP, "record Cart { string id }\n"), of_tag),
        // A type parameter's bound or a field is a type; so is what a clause requires, and a store isn't.
        (
            Type,
            "Cart",
            ("lib/cart.store.lr", "store Cart { mut number n = 0 }\n"),
            of_type,
        ),
        // A function has no members.
        (
            Name,
            "cart",
            CART,
            ("lib/a.lr", "function number f() { return «cart».total }\n"),
        ),
        // Only a tag stands in a `@reads`.
        (
            Name,
            "Cart",
            (SHOP, "record Cart { string id }\n"),
            (
                "db/a.lr",
                "@reads(«Cart»)\nfunction number f() { return 1 }\n",
            ),
        ),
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
/// in a test, rule 5).
#[test]
fn a_mock_is_told_no_function_that_cannot_be_mocked() {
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
    ]);
}

/// Server code can't call what runs in the browser.
#[test]
fn a_function_of_a_client_or_a_worker_file_is_not_told_to_server_code() {
    let total = "export function number total() { return 1 }\n";
    let used = "function number f() { return «total»() }\n";
    for file in ["lib/shop.client.lr", "lib/shop.worker.lr"] {
        for server in ["lib/a.server.lr", "db/a.lr", "routes/route.server.lr"] {
            assert_says_nothing_of_the_file(&[(Name, "total", (file, total), (server, used))]);
        }
    }
}

/// "An `impl` block must be in the file that declares its type", so an import of that type mends nothing.
#[test]
fn the_type_of_an_impl_is_not_told_as_one_to_import() {
    let of_its_own = "impl «Cart» { function number one() { return 1 } }\n";
    let of_an_interface = concat!(
        "interface Priced { function number price() }\n",
        "impl Priced for «Cart» { function number price() { return 1 } }\n",
    );
    for declared in [
        "record Cart { number n }\n",
        "newtype Cart(string)\n",
        "union Cart = Full(number n) | Empty\n",
    ] {
        for used in [of_its_own, of_an_interface] {
            let row = (Type, "Cart", (SHOP, declared), ("lib/a.lr", used));
            assert_says_nothing_of_the_file(&[row]);
        }
    }
}

/// Its functions move with the `impl`, so they need no import of its type either.
#[test]
fn the_type_of_an_impl_is_not_told_in_its_functions_either() {
    let shop = (SHOP, "union Cart = Full(number n) | Empty\n");
    let used = concat!(
        "impl «Cart» {\n",
        "  function «Cart» or(\n",
        "    «Cart» other,\n",
        "  ) {\n",
        "    «Cart» one = other\n",
        "    log.info(one)\n",
        "    return «Cart».Full(1)\n",
        "  }\n",
        "}\n",
    );
    let (of_type, of_value) = (Type.plain("Cart"), Name.plain("Cart"));
    let mut plain = vec![of_type; 4];
    plain.push(of_value);
    assert_shown(&[("lib/a.lr", used)], &plain);
    assert_shown(&[shop, ("lib/a.lr", used)], &plain);
}

/// What stands beside the `impl` stays when that moves, and needs the import still.
#[test]
fn the_type_of_an_impl_is_told_outside_it() {
    let shop = (SHOP, "record Cart { number n }\n");
    let implemented = "impl «Cart» {\n  function number add(«Cart» other) { return other.n }\n}\n";
    let beside = "function number f(«Cart» c) { return c.n }\n";
    let (plain, told) = (Type.plain("Cart"), Type.shared_by("Cart", &[SHOP]));
    let below = format!("{implemented}{beside}");
    assert_shown(
        &[shop, ("lib/a.lr", &below)],
        &[plain.clone(), plain.clone(), told.clone()],
    );
    let above = format!("{beside}{implemented}");
    assert_shown(&[shop, ("lib/a.lr", &above)], &[told, plain.clone(), plain]);
}

/// An import of the name would make the local one "already declared", so whoever follows that advice would
/// get the next error.
#[test]
fn a_name_that_another_body_of_the_file_declares_is_not_told_as_one_to_import() {
    let used = concat!(
        "function number f() {\n  number cart = 2\n  return cart\n}\n",
        "function number g() { return «cart»() }\n",
        "function number h(number cart) { return cart }\n",
    );
    assert_says_nothing_of_the_file(&[(Name, "cart", CART, ("lib/a.lr", used))]);
}
