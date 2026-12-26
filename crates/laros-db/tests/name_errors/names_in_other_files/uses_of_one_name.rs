//! One import mends every use of a name, so people see it once: at the first use. So does any other change that
//! the error says to make elsewhere.

use super::Missing::{Name, Type};
use super::{PART, SHOP, assert_compiles_with, assert_shown, import_of};
use crate::{assert_errors, unknown_function, unknown_or_text};

const CART: &str = "function number cart() { return 1 }\n";

/// Ten uses of `cart` in several declarations, the first of them marked.
const TEN_USES: &str = concat!(
    "number first = «cart»()\n",
    "function number f() {\n  number a = cart()\n  number b = cart()\n  return a + b + cart()\n}\n",
    "function void g(number n = cart()) {\n  log.info(cart())\n  log.info(() => cart())\n",
    "  if (cart() > n) { log.info(1) }\n}\n",
    "record R {\n  number n = cart()\n}\n",
    "number last = cart()\n",
);

/// [`TEN_USES`] with a mark at each of them.
fn all_marked() -> String {
    TEN_USES.replace("«cart»", "cart").replace("cart", "«cart»")
}

#[test]
fn the_import_is_told_at_the_first_of_ten_uses() {
    let files = [(SHOP, CART), ("lib/a.lr", TEN_USES)];
    assert_shown(&files, &[Name.shared_by("cart", &[SHOP])]);
    assert_compiles_with(&files, &import_of("cart", SHOP));
}

/// People see one of them, but each is found, and each knows the import.
#[test]
fn every_one_of_ten_uses_is_found_with_its_import() {
    let files = [(SHOP, CART), ("lib/a.lr", &all_marked())];
    assert_errors(&files, &vec![Name.shared_by("cart", &[SHOP]); 10]);
}

/// There's no import that mends them all, so each may be another slip.
#[test]
fn ten_uses_of_a_name_that_no_file_has_to_use_are_told_each() {
    let everywhere = all_marked();
    for other in [
        ("lib/b.lr", "number other = 1\n"),
        ("lib/shop.test.lr", CART),
    ] {
        let files = [other, ("lib/a.lr", &everywhere)];
        assert_shown(&files, &vec![unknown_function("cart"); 10]);
    }
}

/// Each name is told once, and so is each file that misses it. A mistake of another kind stays beside them.
#[test]
fn each_name_and_each_file_has_its_first_use_told() {
    let shop = concat!(
        "function number cart() { return 1 }\n",
        "record Cart { string id }\n"
    );
    let user = concat!(
        "function number f() {\n  log.info(«cart»())\n  log.info(«nobodys»)\n  return cart()\n}\n",
        "function void g(«Cart» c) {\n  Cart d = c\n  log.info(nobodys)\n}\n",
    );
    let user = user.replace("log.info(nobodys)", "log.info(«nobodys»)");
    let part = "component Basket(«Cart» c) {\n  <p>@{«cart»()}</p>\n  <p>@{cart()}</p>\n}\n";
    let (of_cart, of_type) = (
        Name.shared_by("cart", &[SHOP]),
        Type.shared_by("Cart", &[SHOP]),
    );
    let nobodys = unknown_or_text("nobodys");
    assert_shown(
        &[(SHOP, shop), ("lib/a.lr", &user), (PART, part)],
        &[
            of_cart.clone(),
            nobodys.clone(),
            of_type.clone(),
            nobodys,
            of_type,
            of_cart,
        ],
    );
}

/// A name may be missing as a type here and as a value there. One import mends both, so they're one mistake.
#[test]
fn a_type_and_a_value_that_one_import_mends_are_told_once() {
    let shop = (SHOP, "union Shape = Circle(number n) | Square\n");
    let type_first = "function void f(«Shape» s) { log.info(s) }\nfunction void g() { log.info(Shape.Circle(1)) }\n";
    let value_first = "function void g() { log.info(«Shape».Circle(1)) }\nfunction void f(Shape s) { log.info(s) }\n";
    for (missing, user) in [(Type, type_first), (Name, value_first)] {
        let files = [shop, ("lib/a.lr", user)];
        assert_shown(&files, &[missing.shared_by("Shape", &[SHOP])]);
        assert_compiles_with(&files, &import_of("Shape", SHOP));
    }
}

/// The two uses mean different files, a tag's component and a parameter's record, so each is told.
#[test]
fn two_uses_that_mean_different_files_are_told_each() {
    let part = "components/cart.component.lr";
    let user = "component Basket() { <«Cart» /> }\ncomponent Row(«Cart» c) {\n  <Cart />\n}\n";
    let files = [
        (SHOP, "record Cart { string id }\n"),
        (part, "component Cart() { <p>a</p> }\n"),
        (PART, user),
    ];
    let of_tag = Name.shared_by("Cart", &[part]);
    assert_shown(&files, &[of_tag, Type.shared_by("Cart", &[SHOP])]);
}

/// A line shows one error. Where that's another one than the first use's, the next use is the first that
/// people see, so it's the one to tell of the import.
#[test]
fn a_use_behind_another_error_on_its_line_leaves_the_import_to_the_next_use() {
    let shop = concat!(
        "function number cart() { return 1 }\n",
        "function number total() { return 2 }\n"
    );
    let user = "function void f() {\n  log.info(«cart»(), total())\n  log.info(«total»())\n  log.info(total())\n}\n";
    let told = ["cart", "total"].map(|name| Name.shared_by(name, &[SHOP]));
    assert_shown(&[(SHOP, shop), ("lib/a.lr", user)], &told);
}
