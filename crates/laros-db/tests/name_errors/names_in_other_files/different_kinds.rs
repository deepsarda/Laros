//! Each kind of declaration, in each kind of file that shares it, is told with its import (Language
//! specification → Modules → What a module shares).

use super::Missing::{Name, Type};
use super::{
    PAGE, PART, Row, SERVER, SHOP, after_an_edit, assert_compiles_as, assert_compiles_with,
    assert_shown, assert_told, import_of, project, shown_in,
};
use crate::assert_errors;

#[test]
fn a_name_that_an_ordinary_file_declares_is_told_with_its_import() {
    let rows: [Row<'_>; 15] = [
        // Functions and constants.
        (
            Name,
            "cart",
            (SHOP, "function number cart() { return 1 }\n"),
            ("lib/a.lr", "function number f() { return «cart»() + 1 }\n"),
        ),
        (
            Name,
            "cart",
            (SHOP, "function number cart() { return 1 }\n"),
            (PAGE, "page Home() { <p>@{«cart»()}</p> }\n"),
        ),
        (
            Name,
            "cart",
            (SHOP, "function void cart() { log.info(1) }\n"),
            (PART, "component Basket() { <b on:click=@{«cart»}>a</b> }\n"),
        ),
        (
            Name,
            "limit",
            (SHOP, "number limit = 5\n"),
            (
                "lib/a.lr",
                "function boolean f(number n) { return n > «limit» }\n",
            ),
        ),
        (
            Name,
            "limit",
            (SHOP, "number limit = 5\n"),
            ("lib/a.lr", "number twice = «limit» * 2\n"),
        ),
        // Before a dot.
        (
            Name,
            "title",
            (SHOP, "string title = \"a\"\n"),
            (
                "lib/a.lr",
                "function number f() { return «title».length }\n",
            ),
        ),
        (
            Name,
            "Shape",
            (SHOP, "union Shape = Circle(number r) | Square\n"),
            (
                "lib/a.lr",
                "function void f() { log.info(«Shape».Circle(2)) }\n",
            ),
        ),
        // Types.
        (
            Type,
            "Cart",
            (SHOP, "record Cart { string id }\n"),
            ("lib/a.lr", "function void f(«Cart» c) { log.info(c.id) }\n"),
        ),
        (
            Type,
            "Cart",
            (SHOP, "record Cart { string id }\n"),
            ("lib/a.lr", "record Order { List<«Cart»> carts }\n"),
        ),
        (
            Type,
            "Shape",
            (SHOP, "union Shape = Circle(number r) | Square\n"),
            (PART, "component Basket(«Shape» s) { <p>a</p> }\n"),
        ),
        (
            Type,
            "CartId",
            (SHOP, "newtype CartId(string)\n"),
            ("lib/a.lr", "record Order { «CartId» id }\n"),
        ),
        (
            Type,
            "Named",
            (SHOP, "interface Named { function string label() }\n"),
            (
                "lib/a.lr",
                "function string f<T>(T x) where T is «Named» { return x.label() }\n",
            ),
        ),
        // Tags in markup.
        (
            Name,
            "CartRow",
            (
                "components/cart-row.component.lr",
                "component CartRow() { <p>a</p> }\n",
            ),
            (PAGE, "page Home() { «<CartRow />» }\n"),
        ),
        (
            Name,
            "Gallery",
            (
                "routes/(shop)/products/[id]/gallery.component.lr",
                "component Gallery() { <p>a</p> }\n",
            ),
            (PAGE, "page Home() { «<Gallery />» }\n"),
        ),
        (
            Name,
            "Selection",
            (
                "lib/selection.store.lr",
                "store Selection { mut number n = 0 }\n",
            ),
            (PAGE, "page Home() { «<Selection><p>a</p></Selection>» }\n"),
        ),
    ];
    for (missing, name, shared, used) in rows {
        assert_told(&[shared, used], missing, name, &[shared.0]);
    }
}

/// "Its types, tags and provided types, from anywhere", and its `expose`d functions. An `export`ed one is
/// called only by server code, so that's where it's told.
#[test]
fn a_name_that_a_server_or_a_database_file_shares_is_told_where_it_can_be_used() {
    let exposed = "expose function number total() { return 1 }\n";
    let exported = "export function number total() { return 1 }\n";
    let rows: [Row<'_>; 10] = [
        (
            Name,
            "total",
            (SERVER, exposed),
            (PART, "component Basket() { <p>@{«total»()}</p> }\n"),
        ),
        (
            Name,
            "total",
            (SERVER, exposed),
            (PAGE, "page Home() { <p>@{«total»()}</p> }\n"),
        ),
        (
            Name,
            "total",
            (SERVER, exposed),
            (
                "lib/a.server.lr",
                "function number f() { return «total»() }\n",
            ),
        ),
        (
            Name,
            "total",
            (SERVER, exported),
            (
                "lib/a.server.lr",
                "function number f() { return «total»() }\n",
            ),
        ),
        (
            Type,
            "Cart",
            (SERVER, "record Cart { string id }\n"),
            (PART, "component Basket(«Cart» c) { <p>a</p> }\n"),
        ),
        (
            Type,
            "Cart",
            ("db/carts.lr", "record Cart { string id }\n"),
            (PAGE, "page Home() { List<«Cart»> all = []; <p>a</p> }\n"),
        ),
        (
            Name,
            "Carts",
            ("db/carts.lr", "tag Carts(string owner)\n"),
            (
                "db/a.lr",
                "@reads(«Carts»(owner: owner))\nfunction number f(string owner) { return 1 }\n",
            ),
        ),
        (
            Type,
            "Viewer",
            (
                "lib/viewer.server.lr",
                "record Viewer { string userId }\n@provides\nfunction Viewer viewer() { return Viewer { userId: \"a\" } }\n",
            ),
            (PART, "component Basket() requires «Viewer» { <p>a</p> }\n"),
        ),
        (
            Type,
            "Post",
            (
                "lib/posts.content.lr",
                "collection Post from \"content/posts/*.md\" { string title }\n",
            ),
            (PART, "component Row(«Post» post) { <p>a</p> }\n"),
        ),
        (
            Type,
            "Theme",
            ("lib/theme.store.lr", "store Theme { mut number n = 0 }\n"),
            (PART, "component Basket() uses «Theme» { <p>a</p> }\n"),
        ),
    ];
    for (missing, name, shared, used) in rows {
        assert_told(&[shared, used], missing, name, &[shared.0]);
    }
}

/// "A `.test.lr` file can import a page or a layout, to render it", and nobody else can. What a `mock`
/// replaces is a name like any other.
#[test]
fn a_test_is_told_the_page_that_it_renders_and_the_function_that_it_replaces() {
    let test = "lib/a.test.lr";
    let rows: [Row<'_>; 3] = [
        (
            Name,
            "Home",
            (PAGE, "page Home() { <p>a</p> }\n"),
            (test, "test \"a\" { Screen s = render(«<Home />») }\n"),
        ),
        (
            Name,
            "total",
            (SERVER, "expose function number total() { return 1 }\n"),
            (test, "test \"a\" { «mock total => 2» }\n"),
        ),
        (
            Name,
            "total",
            (SHOP, "function number total() { return 1 }\n"),
            (test, "test \"a\" { assert «total»() == 1 }\n"),
        ),
    ];
    for (missing, name, shared, used) in rows {
        assert_told(&[shared, used], missing, name, &[shared.0]);
    }
}

/// A component's name needn't be its file's, so the import is all that says where it is.
#[test]
fn a_component_in_a_file_of_another_name_is_told_with_that_files_path() {
    let rows = "component CartRow() { <p>a</p> }\ncomponent CartHead() { <p>a</p> }\n";
    let file = ("components/shop/all-rows.component.lr", rows);
    for name in ["CartRow", "CartHead"] {
        let page = format!("page Home() {{ «<{name} />» }}\n");
        assert_told(&[file, (PAGE, &page)], Name, name, &[file.0]);
    }
}

/// The other names of the file's import list are no other file's.
#[test]
fn a_file_that_imports_something_else_from_there_is_told_too() {
    let shop = (
        SHOP,
        "function number cart() { return 1 }\nnumber limit = 5\n",
    );
    for (imports, first) in [
        ("import { limit } from \"./shop\"\n", "limit }"),
        ("import { cart as other } from \"~/lib/shop\"\n", "cart as"),
    ] {
        let file = format!("{imports}function number f() {{ return «cart»() }}\n");
        let files = [shop, ("lib/a.lr", &*file)];
        let told = Name.told_of("cart", &[SHOP]).inserting("cart, ", first);
        assert_shown(&files, &[told]);
        assert_compiles_with(&files, &import_of("cart", SHOP));
        let written = after_an_edit(&files).expect("an edit");
        assert_compiles_as(&files, &written);
    }
}

/// "Its `export`ed functions, from anywhere: only browser code may call them", and a worker's are called by
/// the page's code. Its types go anywhere.
#[test]
fn a_function_of_a_client_or_a_worker_file_is_told_where_the_page_runs() {
    let total = "export function number total() { return 1 }\n";
    let used = "component Basket() { <b on:click=@{() => log.info(«total»())}>a</b> }\n";
    let cart = "record Cart { string id }\n";
    for file in ["lib/shop.client.lr", "lib/shop.worker.lr"] {
        assert_told(&[(file, total), (PART, used)], Name, "total", &[file]);
        let server = "function void f(«Cart» c) { log.info(c.id) }\n";
        assert_told(
            &[(file, cart), ("lib/a.server.lr", server)],
            Type,
            "Cart",
            &[file],
        );
    }
}

/// "The function a page names in `@shared(paths: ...)` runs at build and never in the browser, so it needn't
/// be exposed: the page imports it as an `export`ed function."
#[test]
fn a_page_is_told_the_exported_function_that_lists_its_paths() {
    let server = (
        SERVER,
        "export function List<string> articlePaths() { return [] }\n",
    );
    let page = "@shared(paths: «articlePaths»())\npage Article(string slug) { <p>@{slug}</p> }\n";
    let page = ("routes/blog/[slug]/page.lr", page);
    assert_told(&[server, page], Name, "articlePaths", &[SERVER]);
}

/// A field, an argument and a member with the name are no names in scope, so an import takes nothing away.
#[test]
fn a_file_with_a_field_of_the_name_is_told_too() {
    let used = concat!(
        "record R { number cart }\n",
        "function number g(number n) { return n }\n",
        "function number f(R r) { return g(n: r.cart) + «cart»() + R { cart: 1 }.cart }\n",
    );
    let shop = (SHOP, "function number cart() { return 1 }\n");
    assert_told(&[shop, ("lib/a.lr", used)], Name, "cart", &[SHOP]);
}

/// "A name with the wrong first letter is one error, where it's declared". Other files are told the name that
/// it will have, and a use of that name compiles once both are mended.
#[test]
fn a_name_with_the_wrong_first_letter_in_its_file_is_told_as_it_will_be() {
    let user = ("lib/a.lr", "function number f() { return «cart»() }\n");
    let right = (SHOP, "function number cart() { return 1 }\n");
    assert_told(&[right, user], Name, "cart", &[SHOP]);
    let expected = shown_in(&project(&[right, user]).0, &[right, user]);
    for wrong in ["Cart", "CART"] {
        let wrong = right.1.replace("cart", wrong);
        let files = [(SHOP, &*wrong), user];
        let shown = shown_in(&project(&files).0, &files);
        let of_user: Vec<_> = shown.iter().filter(|(path, ..)| path == user.0).collect();
        assert_eq!(of_user, expected.iter().collect::<Vec<_>>(), "{wrong}");
        assert_eq!(shown.len(), 2, "{shown:?}");
    }
}

/// Only the type of an `impl` has to be declared in its file. Its interface may be another file's, and so may
/// the types in its methods.
#[test]
fn the_interface_of_an_impl_and_the_types_in_its_methods_are_told_with_their_import() {
    let shop = "interface Priced { function number price() }\nrecord Item { number n }\n";
    let cart = "record Cart { number n }\n";
    for (name, used) in [
        (
            "Priced",
            "impl «Priced» for Cart { function number price() { return self.n } }\n",
        ),
        (
            "Item",
            "impl Cart { function boolean has(«Item» item) { return item.n == self.n } }\n",
        ),
        (
            "Item",
            "impl Cart {\n  function «Item» first() { return Item { n: self.n } }\n}\n",
        ),
        (
            "Item",
            "impl Cart {\n  function number first() {\n    «Item» item = { n: self.n }\n    return item.n\n  }\n}\n",
        ),
    ] {
        let used = format!("{cart}{used}");
        assert_told(&[(SHOP, shop), ("lib/a.lr", &used)], Type, name, &[SHOP]);
    }
}

/// The two names of one `impl`, both another file's: its interface can be imported, its type can't.
#[test]
fn an_impl_that_misses_both_its_names_is_told_the_import_of_its_interface_alone() {
    let shop = "interface Priced { function number price() }\nrecord Cart { number n }\n";
    let used = "impl «Priced» for «Cart» { function number price() { return 1 } }\n";
    assert_errors(
        &[(SHOP, shop), ("lib/a.lr", used)],
        &[Type.shared_by("Priced", &[SHOP]), Type.plain("Cart")],
    );
}
