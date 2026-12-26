//! Names that a file can use as another one has them, where importing the very name isn't the way: it's imported
//! under another name already, a body here has the name too, it's a database file's function, or it's spelled in
//! another letter case (Language specification → Declarations → Scope).

use laros_diagnostics::{Arg, NoteId};

use super::Missing::{Name, Type};
use super::{Missing, PART, SHOP, assert_mended_by, import_of, module_of};
use crate::{Expected, assert_no_errors};

const USER: &str = "lib/a.lr";
const CART: &str = "function number cart() { return 1 }\n";

/// "One that this file imports already, under another name: write that name". Every use has to change, so each
/// is told. Another file that has one too says nothing new.
#[test]
fn a_name_that_is_imported_under_another_one_is_told_that_one_at_each_use() {
    let other = (
        "lib/b.lr",
        "function number cart() { return 2 }\nrecord User { string id }\n",
    );
    for (missing, name, here, declared, used) in [
        (
            Name,
            "cart",
            "shopCart",
            CART,
            "import { cart as shopCart } from \"./shop\"\nnumber n = «cart»()\nfunction number f() { return «cart»() }\n",
        ),
        // A body here has the name as well.
        (
            Name,
            "cart",
            "shopCart",
            CART,
            "import { cart as shopCart } from \"~/lib/shop\"\nfunction number f(number cart) { return cart }\nnumber n = «cart»()\nnumber m = «cart»()\n",
        ),
        (
            Type,
            "User",
            "Person",
            "record User { string id }\n",
            "import { User as Person } from \"./shop\"\nfunction string f(«User» u) { return u.id }\nrecord Pair { «User» a }\n",
        ),
    ] {
        let told = missing.called(name, here, SHOP);
        let mended = used.replace(&format!("«{name}»"), here);
        assert_mended_by(
            &[other, (SHOP, declared), (USER, used)],
            &[told.clone(), told],
            &[&[(USER, &mended)]],
        );
    }
}

/// The error for `name` of the file at `path` where a body of the file has that name too, and `free` is one
/// that nothing here has.
fn two_ways_to_import(missing: Missing, name: &str, path: &str, free: &str) -> Expected {
    let module = module_of(path);
    let ways = vec![
        NoteId::ImportUnderAnotherName.with([path, name, &module, free]),
        NoteId::OrRenameYours.with([name, &module]),
    ];
    missing.saying(name, ways)
}

/// "Import it under another one, like `shopCart` for the `cart` of `lib/shop.lr`, or rename the other." Where
/// `shopCart` is taken, or the file's name makes no name or says nothing new, it's `otherCart`.
#[test]
fn a_name_that_a_body_here_has_too_is_told_both_ways_to_import_it() {
    let parameter = "function number f(number cart) { return cart }\n";
    let uses = |first: &str, second: &str| {
        format!("function number g() {{ return {first}() }}\nnumber n = {second}()\n")
    };
    for (path, above, free) in [
        (
            SHOP,
            "function number f() {\n  number cart = 2\n  return cart\n}\n",
            "shopCart",
        ),
        (SHOP, parameter, "shopCart"),
        ("lib/cart.lr", parameter, "otherCart"),
        ("lib/shop-items.lr", parameter, "otherCart"),
        ("lib/[id].lr", parameter, "otherCart"),
        (
            SHOP,
            "function number f(number cart, number shopCart) { return cart + shopCart }\n",
            "otherCart",
        ),
        (
            SHOP,
            "number shopCart = 3\nfunction number f(number cart) { return cart + shopCart }\n",
            "otherCart",
        ),
        (
            SHOP,
            "import { shopCart } from \"./b\"\nfunction number f(number cart) { return cart + shopCart }\n",
            "otherCart",
        ),
    ] {
        let other = ("lib/b.lr", "number shopCart = 3\n");
        let import = format!("import {{ cart as {free} }} from \"{}\"", module_of(path));
        let imported_as = format!("{import}\n{above}{}", uses(free, free));
        let import = import_of("cart", path);
        let renamed = format!(
            "{import}\n{}{}",
            above.replace("cart", "basket"),
            uses("cart", "cart")
        );
        assert_mended_by(
            &[
                other,
                (path, CART),
                (USER, &format!("{above}{}", uses("«cart»", "cart"))),
            ],
            &[two_ways_to_import(Name, "cart", path, free)],
            &[&[(USER, &imported_as)], &[(USER, &renamed)]],
        );
    }
}

#[test]
fn a_type_that_a_type_parameter_here_is_called_like_is_told_both_ways_to_import_it() {
    let above = "function User same<User>(User u) { return u }\n";
    let import = import_of("User", SHOP);
    assert_mended_by(
        &[
            (SHOP, "record User { string id }\n"),
            (
                USER,
                &format!("{above}function string f(«User» u) {{ return u.id }}\n"),
            ),
        ],
        &[two_ways_to_import(Type, "User", SHOP, "ShopUser")],
        &[
            &[(
                USER,
                &format!(
                    "import {{ User as ShopUser }} from \"~/lib/shop\"\n{above}function string f(ShopUser u) {{ return u.id }}\n"
                ),
            )],
            &[(
                USER,
                &format!(
                    "{import}\nfunction T same<T>(T u) {{ return u }}\nfunction string f(User u) {{ return u.id }}\n"
                ),
            )],
        ],
    );
}

const DB: &str = "db/shop.lr";

/// "A `db/` function, for a server file, another `db/` file, an ordinary file or a test: write
/// `db.todos.all()?`", and without the call where there's none. Every use has to change, so each is told.
#[test]
fn a_database_function_is_told_as_it_is_written_behind_db_at_each_use() {
    let (called, named) = ("db.shop.total()?", "db.shop.total");
    let functions =
        "function number f() { return «total»() }\nfunction number g() { return «total»() }\n";
    let in_a_test = "test \"a\" {\n  assert «total»() == 1\n  assert «total»() == 1\n}\n";
    for (path, used, code) in [
        ("lib/a.server.lr", functions, called),
        ("routes/shop/route.server.lr", functions, called),
        ("db/a.lr", functions, called),
        (USER, functions, called),
        ("lib/a.test.lr", in_a_test, called),
        (
            "lib/a.server.lr",
            "function void f() {\n  log.info(«total»)\n  log.info(«total»)\n}\n",
            named,
        ),
    ] {
        let told = Name.saying("total", vec![NoteId::WriteThroughDb.with([DB, code])]);
        let mended = used
            .replace("«total»()", "«total»")
            .replace("«total»", code);
        assert_mended_by(
            &[(DB, "function number total() { return 1 }\n"), (path, used)],
            &[told.clone(), told],
            &[&[(path, &mended)]],
        );
    }
}

/// The word of another language gives way, as it does to an import. A `mock` names the function alone.
#[test]
fn a_database_function_is_told_to_a_mock_and_in_place_of_another_languages_word() {
    let shop = "function number len(string s) { return s.length }\n";
    for (path, used, code, mended) in [
        (
            "lib/a.test.lr",
            "test \"a\" { «mock len => 2» }\n",
            "db.shop.len",
            "test \"a\" { mock db.shop.len => 2 }\n",
        ),
        (
            "lib/a.server.lr",
            "function number f() { return «len»(\"a\") }\n",
            "db.shop.len()?",
            "function number f() { return db.shop.len(\"a\")? }\n",
        ),
    ] {
        let told = Name.saying("len", vec![NoteId::WriteThroughDb.with([DB, code])]);
        assert_mended_by(&[(DB, shop), (path, used)], &[told], &[&[(path, mended)]]);
    }
}

/// "One whose letters differ only in their case: write it the same way, and import it." Every use has to
/// change, so each is told.
#[test]
fn a_name_in_another_letter_case_is_told_as_it_is_spelled_at_each_use() {
    let part = "components/shop-cart.component.lr";
    for (missing, name, right, (path, declared), (user, used)) in [
        (
            Name,
            "userid",
            "userId",
            (SHOP, "function string userId() { return \"a\" }\n"),
            (USER, "string a = «userid»()\nstring b = «userid»()\n"),
        ),
        (
            Type,
            "Userid",
            "UserId",
            (SHOP, "newtype UserId(string)\n"),
            (USER, "record A { «Userid» id }\nrecord B { «Userid» id }\n"),
        ),
        (
            Name,
            "Shopcart",
            "ShopCart",
            (part, "component ShopCart() { <p>a</p> }\n"),
            (
                PART,
                "component Basket() {\n  <«Shopcart» />\n  <«Shopcart» />\n}\n",
            ),
        ),
    ] {
        let help: Vec<Arg> = vec![NoteId::SpelledOtherwise.with([path, right, &module_of(path)])];
        let told = missing.saying(name, help);
        let mended = used.replace(['«', '»'], "").replace(name, right);
        let mended = format!("{}\n{mended}", import_of(right, path));
        assert_mended_by(
            &[(path, declared), (user, used)],
            &[told.clone(), told],
            &[&[(user, &mended)]],
        );
    }
}

/// The same words where nothing is missing: the function is this file's own, or a name of the body's.
#[test]
fn a_name_that_is_found_here_has_no_error_beside_a_database_file_and_another_letter_case() {
    let shop = (
        DB,
        "function number total() { return 1 }\nfunction number twice() { return total() * 2 }\n",
    );
    let other = (SHOP, "function number toTal() { return 1 }\n");
    for used in [
        "function number total() { return 1 }\nfunction number f() { return total() + db.shop.total()? }\n",
        "function number f(number total) { return total + db.shop.total()? }\n",
        "import { toTal } from \"~/lib/shop\"\nfunction number f() { return toTal() }\nfunction number total() { return 2 }\n",
    ] {
        assert_no_errors(&[shop, other, ("lib/a.server.lr", used)]);
    }
}
