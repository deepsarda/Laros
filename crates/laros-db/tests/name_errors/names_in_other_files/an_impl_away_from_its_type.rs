//! An `impl` whose type isn't declared in its file. "An `impl` block must be in the file that declares its type",
//! so it's an error with that type imported too, and "built-in types, types from npm packages and types that
//! another file declares can't get an `impl`" (Language specification → Types → Where an impl block goes, rule 1).

use laros_diagnostics::{Arg, NoteId, messages::F061};

use super::Missing::Type;
use super::{SHOP, assert_mended_by, assert_shown, import_of};
use crate::{Expected, assert_errors, assert_no_errors, error};

const USER: &str = "lib/a.lr";
const CART: &str = "record Cart { number n }\n";
const CART_UNION: &str = "union Cart = Full(number n) | Empty\n";

/// The error at the type `name` of an `impl`, whose `files` have that type.
fn belongs_in(name: &str, files: &[&str]) -> Expected {
    let lines = files.iter().map(|&file| NoteId::MoveTheImplTo.with([file]));
    in_another_file(name, lines.collect())
}

fn in_another_file(name: &str, lines: Vec<Arg>) -> Expected {
    let ways = NoteId::Lines.with(lines);
    error(F061::InAnotherFile { name, ways })
}

/// The three kinds that take an `impl`, each with one of its own functions and with an interface's.
#[test]
fn an_impl_goes_to_the_file_that_declares_its_type() {
    let own = "impl «Cart» { function number one() { return 1 } }\n";
    let priced = "interface Priced { function number price() }\n";
    let for_priced = "impl Priced for «Cart» { function number price() { return 1 } }\n";
    let used = "number a = 1\n";
    for declared in [CART, "newtype Cart(string)\n", CART_UNION] {
        let told = [belongs_in("Cart", &[SHOP])];
        let moved = format!("{declared}{}", own.replace(['«', '»'], ""));
        let files = [(SHOP, declared), (USER, own)];
        assert_mended_by(&files, &told, &[&[(SHOP, &moved), (USER, used)]]);

        let moved = format!(
            "{}\n{declared}{}",
            import_of("Priced", USER),
            for_priced.replace(['«', '»'], "")
        );
        let files = [(SHOP, declared), (USER, &format!("{priced}{for_priced}"))];
        assert_mended_by(&files, &told, &[&[(SHOP, &moved), (USER, priced)]]);
    }
}

/// An import of the type doesn't help, whatever the file calls it.
#[test]
fn an_impl_of_an_imported_type_goes_to_that_types_file() {
    for (import, name) in [
        ("import { Cart } from \"./shop\"\n", "Cart"),
        ("import { Cart as Basket } from \"~/lib/shop\"\n", "Basket"),
    ] {
        let used =
            format!("{import}impl «{name}» {{ function number one() {{ return self.n }} }}\n");
        let moved = format!("{CART}impl Cart {{ function number one() {{ return self.n }} }}\n");
        assert_mended_by(
            &[(SHOP, CART), (USER, &used)],
            &[belongs_in(name, &[SHOP])],
            &[&[(SHOP, &moved), (USER, "number a = 1\n")]],
        );
    }
}

/// Its functions move with it, so what they miss is the one mistake. Every use knows that, and people see it once.
#[test]
fn the_type_in_the_functions_of_an_impl_is_no_mistake_of_its_own() {
    let functions = concat!(
        "  function Cart or(\n",
        "    Cart other,\n",
        "  ) {\n",
        "    Cart one = other\n",
        "    log.info(one)\n",
        "    return Cart.Full(1)\n",
        "  }\n",
        "}\n",
    );
    let used = format!("impl «Cart» {{\n{functions}");
    let moved = format!("{CART_UNION}impl Cart {{\n{functions}");
    let told = belongs_in("Cart", &[SHOP]);
    let project = [(SHOP, CART_UNION), (USER, &*used)];
    assert_mended_by(
        &project,
        std::slice::from_ref(&told),
        &[&[(SHOP, &moved), (USER, "number a = 1\n")]],
    );
    let marked = used.replace("«Cart»", "Cart").replace("Cart", "«Cart»");
    assert_errors(&[(SHOP, CART_UNION), (USER, &marked)], &vec![told; 5]);
}

/// What stands beside the `impl` stays when that moves, and needs the import still.
#[test]
fn the_type_of_an_impl_is_told_with_its_import_beside_the_impl() {
    let implemented = "impl «Cart» {\n  function number add(Cart other) { return other.n }\n}\n";
    let beside = "function number f(«Cart» c) { return c.n }\n";
    let (to_move, to_import) = (belongs_in("Cart", &[SHOP]), Type.shared_by("Cart", &[SHOP]));
    let moved = format!("{CART}{}", implemented.replace(['«', '»'], ""));
    let imported = format!(
        "{}\n{}",
        import_of("Cart", SHOP),
        beside.replace(['«', '»'], "")
    );
    for (used, told) in [
        (
            format!("{implemented}{beside}"),
            [to_move.clone(), to_import.clone()],
        ),
        (format!("{beside}{implemented}"), [to_import, to_move]),
    ] {
        assert_mended_by(
            &[(SHOP, CART), (USER, &used)],
            &told,
            &[&[(SHOP, &moved), (USER, &imported)]],
        );
    }
}

/// The two names of one `impl`, both another file's: its interface can be imported, its type can't. A line
/// shows one of them.
#[test]
fn an_impl_that_misses_its_interface_too_is_told_that_ones_import() {
    let shop = "interface Priced { function number price() }\nrecord Cart { number n }\n";
    let implemented = "impl Priced for Cart { function number price() { return 1 } }\n";
    let used = "impl «Priced» for «Cart» { function number price() { return 1 } }\n";
    let told = [
        Type.shared_by("Priced", &[SHOP]),
        belongs_in("Cart", &[SHOP]),
    ];
    assert_errors(&[(SHOP, shop), (USER, used)], &told);
    assert_no_errors(&[
        (SHOP, &format!("{shop}{implemented}")),
        (USER, "number a = 1\n"),
    ]);
}

/// Nothing says which of them is meant, so each has its line, three at the most.
#[test]
fn several_files_that_declare_the_type_have_a_line_each() {
    let used = "impl «Cart» { function number one() { return 1 } }\n";
    let paths = ["lib/b.lr", "lib/c.lr", "app/b.lr", "util/b.lr", "util/c.lr"];
    for count in 2..=5 {
        let mut files: Vec<_> = paths[..count]
            .iter()
            .rev()
            .map(|&path| (path, CART))
            .collect();
        files.push((USER, used));
        let told = paths[..count].iter().take(3);
        let mut lines: Vec<Arg> = told
            .map(|&path| NoteId::MoveTheImplTo.with([path]))
            .collect();
        match count {
            4 => lines.push(NoteId::OneMoreFileHasOne.into()),
            5 => lines.push(NoteId::MoreFilesHaveOne.with([2])),
            _ => {}
        }
        assert_shown(&files, &[in_another_file("Cart", lines)]);
    }
}

/// "To add methods to one of those, wrap it in a newtype." Or a function that takes the value does it.
#[test]
fn a_type_that_no_file_of_the_project_declares_is_told_what_to_write_instead() {
    let binding = ("bindings/rows.ts", "export type Row = { a: string }\n");
    let function = "{ function string label() { return \"a\" } }\n";
    let built_in = |name| error(F061::BuiltIn { name });
    let not_in_laros = |name| error(F061::NotInLaros { name });
    for (import, name, told) in [
        ("", "string", built_in("string")),
        ("", "number", built_in("number")),
        ("", "PlainDate", built_in("PlainDate")),
        ("", "dom.Event", not_in_laros("dom.Event")),
        (
            "import Stripe from \"stripe\"\n",
            "Stripe.Customer",
            not_in_laros("Stripe.Customer"),
        ),
        (
            "import { Row } from \"~/bindings/rows.ts\"\n",
            "Row",
            not_in_laros("Row"),
        ),
    ] {
        let used = format!("{import}impl «{name}» {function}");
        let own_function =
            format!("{import}function string label({name} value) {{ return \"a\" }}\n");
        let own_type = format!("{import}newtype Label({name})\nimpl Label {function}");
        assert_mended_by(
            &[binding, (USER, &used)],
            &[told],
            &[&[(USER, &own_function)], &[(USER, &own_type)]],
        );
    }
}

/// A misspelled type is that mistake alone. So is one that takes no `impl` anywhere, an interface.
#[test]
fn a_type_that_no_file_has_for_an_impl_is_only_missing() {
    let shop = (SHOP, "interface Priced { function number price() }\n");
    for name in ["Crat", "Priced"] {
        let used = format!("impl «{name}» {{ function number one() {{ return 1 }} }}\n");
        assert_shown(&[shop, (USER, &used)], &[Type.plain(name)]);
    }
}

/// "What a test's file declares" is there for its tests, so no `impl` of another file belongs there.
#[test]
fn an_impl_is_not_told_to_go_to_a_tests_file() {
    let used = "impl «Cart» { function number one() { return 1 } }\n";
    let test = ("lib/shop.test.lr", CART);
    assert_shown(&[test, (USER, used)], &[Type.plain("Cart")]);
    let told = [belongs_in("Cart", &[SHOP])];
    assert_shown(&[test, (SHOP, CART), (USER, used)], &told);
}

/// "Allowed: `User` is declared in this file", whatever other files declare or import.
#[test]
fn an_impl_beside_its_type_has_no_error() {
    let other = ("lib/b.lr", CART);
    let priced = (SHOP, "interface Priced { function number price() }\n");
    for used in [
        "record Cart { number n }\nimpl Cart { function number one() { return self.n } }\n",
        "impl Cart { function number one() { return self.n } }\nrecord Cart { number n }\n",
        "import { Cart as Other } from \"./b\"\nrecord Cart { number n }\nimpl Cart { function number add(Other o) { return o.n } }\n",
        "import { Priced } from \"./shop\"\nrecord Cart { number n }\nimpl Priced for Cart { function number price() { return self.n } }\n",
        "newtype Email(string)\nimpl Email { function string shout() { return self.value } }\n",
        "function string shout(string text) { return text }\n",
    ] {
        assert_no_errors(&[other, priced, (USER, used)]);
    }
}
