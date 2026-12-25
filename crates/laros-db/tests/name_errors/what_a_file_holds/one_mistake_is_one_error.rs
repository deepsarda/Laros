//! What follows from a declaration in the wrong file, or from one that a slip lost, adds no error: "One
//! mistake is one error" (Compiler → 10. The front end → The parser → Recovery). The file doesn't lack
//! what stands there with a mistake in it, and the names of a misplaced declaration are still declared.

use laros_base::ItemKind;
use laros_diagnostics::{
    Arg, NoteId,
    messages::{F002, F020, F060, S159},
};
use laros_hir::FileKind;

use super::errors::{export_that_shares_nothing, missing, not_taken};
use super::{File, TYPES_FILE};
use crate::{Expected, assert_errors, assert_errors_and_misnamed, error, expected_found, unknown};

/// `F057`, at the word of `name`, a declaration of `kind`, in a file of the kind `file`. A file for it alone
/// could be called `own_file`.
fn misplaced(file: FileKind, kind: ItemKind, name: &str, own_file: &str) -> Expected {
    not_taken(&File::of(file), kind, name, own_file)
}

/// "The last one waits until nothing else is found in the file, since any other mistake may be the page
/// that's missing" (Modules → File kinds): each file has the one error of its mistake, whichever it is and
/// wherever it stands, and the one of what it lacks once that's put right.
#[test]
fn a_file_with_any_other_mistake_does_not_lack_its_page_yet() {
    let page = FileKind::Page;
    for (kind, wrong, expected, right) in [
        // In how it's written.
        (
            page,
            "function void save(«» { }\n",
            expected_found(NoteId::Quoted.with([")"]), "{"),
            "function void save() { }\n",
        ),
        // A name that nothing declares, in a function and in markup.
        (
            page,
            "function number twice(number n) { return n + «nope» }\n",
            unknown("nope", None),
            "function number twice(number n) { return n + n }\n",
        ),
        (
            FileKind::Layout,
            "component Card() { <p>@{«nope»}</p> }\n",
            unknown("nope", None),
            "component Card() { <p>card</p> }\n",
        ),
        // An import.
        (
            FileKind::Config,
            "import { a } from «\"~/lib/none\"»\n",
            error(F002::Unknown {
                found: "~/lib/none",
                file: "lib/none.lr",
            }),
            "import { Visit } from \"~/lib/types\"\n",
        ),
        // A declaration that the file doesn't take: it may be the page, by another name.
        (
            FileKind::Layout,
            "«page» Home() { <h1>Home</h1> }\n",
            misplaced(FileKind::Layout, ItemKind::Page, "Home", ""),
            "",
        ),
        (
            page,
            "«layout» Frame(Markup children) { <main>@{children}</main> }\n",
            misplaced(page, ItemKind::Layout, "Frame", ""),
            "",
        ),
        (
            FileKind::NotFound,
            "«store» Cart { mut number count = 0 }\n",
            misplaced(FileKind::NotFound, ItemKind::Store, "Cart", "cart.store.lr"),
            "",
        ),
        // A word that isn't needed.
        (
            FileKind::Forbidden,
            "«export» number limit = 3\n",
            export_that_shares_nothing(F060::NotImportable {
                file: "lib/words.lr",
            }),
            "number limit = 3\n",
        ),
    ] {
        let path = File::of(kind).path;
        println!("{path}:\n{wrong}");
        assert_errors(&[TYPES_FILE, (path, wrong)], &[expected]);
        assert_errors_and_misnamed(&[TYPES_FILE, (path, right)], (path, &missing(kind)), &[]);
    }
}

/// A file in another letter case is one of the kind its name was meant to give it, and the name is the
/// mistake to put right first.
#[test]
fn a_misnamed_file_does_not_lack_its_page_yet() {
    let name = error(F020 {
        found: "routes/Page.lr",
        right: "page.lr",
        kind: NoteId::PageOf.with(["/"]),
    })
    .renamed_to("routes/page.lr");
    assert_errors_and_misnamed(&[("routes/Page.lr", "")], ("routes/Page.lr", &name), &[]);
}

/// Neither is a second one of what the file must have, since it takes no page at all.
#[test]
fn two_pages_in_a_layouts_file_are_each_in_the_wrong_file() {
    assert_errors(
        &[(
            "routes/layout.lr",
            concat!(
                "«page» Home() { <h1>Home</h1> }\n",
                "layout Frame(Markup children) { <main>@{children}</main> }\n",
                "«page» About() { <h1>About</h1> }\n",
            ),
        )],
        &[
            misplaced(FileKind::Layout, ItemKind::Page, "Home", ""),
            misplaced(FileKind::Layout, ItemKind::Page, "About", ""),
        ],
    );
}

/// `S159`, at a word that's nearly `keyword`.
fn misspelled(word: &str, keyword: &str) -> Expected {
    error(S159 {
        word,
        fix: NoteId::DidYouMeanTheKeyword.with([keyword]),
    })
}

#[test]
fn a_page_a_layout_or_a_config_lost_to_a_slip_has_the_error_of_the_slip_alone() {
    let paren = || expected_found(NoteId::Quoted.with([")"]), "{");
    for (path, text, expected) in [
        (
            "routes/page.lr",
            "«pag» Home() { <h1>Home</h1> }\n",
            misspelled("pag", "page"),
        ),
        (
            "routes/page.lr",
            "«Page» Home() { <h1>Home</h1> }\n",
            misspelled("Page", "page"),
        ),
        (
            "routes/page.lr",
            "page«» () { <h1>Home</h1> }\n",
            expected_found(Arg::from(NoteId::AName), "("),
        ),
        (
            "routes/page.lr",
            "page Home(«» { <h1>Home</h1> }\n",
            paren(),
        ),
        (
            "routes/layout.lr",
            "«layot» Frame(Markup children) { <main>@{children}</main> }\n",
            misspelled("layot", "layout"),
        ),
        (
            "app.config.lr",
            "«cofig» { }\n",
            misspelled("cofig", "config"),
        ),
    ] {
        println!("{path}: {text}");
        assert_errors(&[(path, text)], &[expected]);
    }
}

/// Its name is declared, and shared as the file's kind shares it.
#[test]
fn a_misplaced_declaration_used_in_other_files_is_the_one_error() {
    let ordinary = |kind, name, file| misplaced(FileKind::Ordinary, kind, name, file);
    assert_errors(
        &[
            ("lib/card.lr", "«component» Card() { <p>card</p> }\n"),
            (
                "routes/page.lr",
                "import { Card } from \"~/lib/card\"\npage Home() { <Card /> }\n",
            ),
        ],
        &[ordinary(ItemKind::Component, "Card", "card.component.lr")],
    );
    assert_errors(
        &[
            ("lib/cart.lr", "«store» Cart { mut number count = 0 }\n"),
            (
                "lib/total.component.lr",
                concat!(
                    "import { Cart } from \"~/lib/cart\"\n",
                    "component Total() { <p>@{Cart.count}</p> }\n",
                ),
            ),
        ],
        &[ordinary(ItemKind::Store, "Cart", "cart.store.lr")],
    );
    assert_errors(
        &[
            ("lib/tags.lr", "«tag» Todos\n"),
            (
                "db/todos.lr",
                concat!(
                    "import { Todos } from \"~/lib/tags\"\n",
                    "@writes(Todos)\nfunction void add(string id) { }\n",
                ),
            ),
        ],
        &[ordinary(ItemKind::Tag, "Todos", "")],
    );
    assert_errors(
        &[
            ("lib/money.lr", "@maxAge(365d)\n«cookie» string currency\n"),
            (
                "lib/money.server.lr",
                concat!(
                    "import { currency } from \"~/lib/money\"\n",
                    "expose function string now() { return currency.value }\n",
                ),
            ),
        ],
        &[ordinary(ItemKind::Cookie, "currency", "currency.server.lr")],
    );
}

#[test]
fn a_misplaced_declaration_used_in_its_own_file_is_the_one_error() {
    assert_errors(
        &[(
            "lib/total.component.lr",
            concat!(
                "«store» Cart { mut number count = 0 }\n",
                "component Total() { <p>@{Cart.count}</p> }\n",
            ),
        )],
        &[misplaced(
            FileKind::Component,
            ItemKind::Store,
            "Cart",
            "cart.store.lr",
        )],
    );
}

/// A method and an interface's function are no declarations of the file.
#[test]
fn what_a_misplaced_declaration_holds_has_no_error_of_its_own() {
    assert_errors(
        &[(
            "tokens.lr",
            concat!(
                "tokens { color { ink: \"black\" } }\n",
                "interface «Named» {\n",
                "  function string label()\n",
                "  function string hint()\n",
                "}\n",
            ),
        )],
        &[misplaced(
            FileKind::Tokens,
            ItemKind::Interface,
            "Named",
            "",
        )],
    );
}

/// A mistake inside it is one of its own.
#[test]
fn an_undeclared_name_in_a_misplaced_declaration_is_an_error_beside_it() {
    assert_errors(
        &[(
            "lib/card.lr",
            "«component» Card() {\n  <p>@{«nope»}</p>\n}\n",
        )],
        &[
            misplaced(
                FileKind::Ordinary,
                ItemKind::Component,
                "Card",
                "card.component.lr",
            ),
            unknown("nope", None),
        ],
    );
}
