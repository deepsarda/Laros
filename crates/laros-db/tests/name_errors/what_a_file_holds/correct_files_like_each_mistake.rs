//! The other side of each error: the correct file that looks most like the mistake has none. Each kind
//! of file with all it may hold at once is in `valid_files.rs`.

use laros_base::ItemKind;
use laros_hir::FileKind;

use super::errors::not_taken;
use super::{DECLARATIONS, Declaration, FILES, File, TYPES_FILE};
use crate::{assert_errors, assert_no_errors};

/// The files that take a declaration of `kind` where most files don't, by the advice of the error: "Move
/// `Todos` to a file that ends in `.server.lr`, or to one in `db/`." An `impl` has its type there.
fn where_it_goes(kind: ItemKind) -> &'static [&'static str] {
    match kind {
        ItemKind::Page => &["routes/page.lr", "routes/[id]/page.lr"],
        ItemKind::Layout => &["routes/layout.lr", "routes/shop/layout.lr"],
        ItemKind::Component => &["lib/b.component.lr", "routes/b.component.lr"],
        ItemKind::Store => &["lib/b.store.lr"],
        ItemKind::Collection => &["lib/b.content.lr"],
        ItemKind::Tag => &["lib/b.server.lr", "db/b.lr"],
        ItemKind::Session | ItemKind::Cookie | ItemKind::Metric => {
            &["lib/b.server.lr", "routes/b/route.server.lr"]
        }
        ItemKind::Config => &["app.config.lr"],
        ItemKind::Tokens | ItemKind::Theme => &["tokens.lr"],
        ItemKind::Function
        | ItemKind::Constant
        | ItemKind::Record
        | ItemKind::Union
        | ItemKind::Newtype
        | ItemKind::Interface
        | ItemKind::Impl => &["lib/b.lr", "routes/b.lr"],
        ItemKind::Test | ItemKind::Setup => &[],
    }
}

/// Like `F057`: the declaration stands where the advice of its error moves it, beside the file that
/// takes none, which holds what it's there for.
#[test]
fn a_declaration_in_the_file_that_its_advice_names_has_no_error() {
    let mut moved = 0;
    for file in FILES.map(File::of) {
        for kind in DECLARATIONS.into_iter().filter(|&kind| !file.takes(kind)) {
            let declaration = Declaration::of(kind);
            let text = format!("{}{}", declaration.above, declaration.written);
            for path in where_it_goes(kind) {
                println!("from {} to {path}:\n{text}", file.path);
                assert_no_errors(&[TYPES_FILE, (file.path, file.whole()), (path, &text)]);
                moved += 1;
            }
        }
    }
    assert!(moved > 200, "{moved} declarations moved");
}

/// Like `F057`: "Move the `impl` of `Shelf` to the file that has `Shelf` in it." That's the file it was
/// imported from, or the one that `Shelf` goes to by the advice of its own error.
#[test]
fn an_impl_moved_from_the_tokens_to_the_file_of_its_type_has_no_error() {
    let tokens = "tokens { color { ink: \"black\" } }\n";
    let shelf = "record Shelf { string title }\n";
    let impl_of_shelf = "impl Shelf { function string label() { return self.title } }\n";
    let marked = format!("«{}»\n", impl_of_shelf.trim_end());
    let misplaced = |kind, name| not_taken(&File::of(FileKind::Tokens), kind, name, "");
    let words = [shelf, impl_of_shelf].concat();

    let import = "import { Shelf } from \"~/lib/words\"\n";
    assert_errors(
        &[
            ("lib/words.lr", shelf),
            ("tokens.lr", &[import, tokens, &marked].concat()),
        ],
        &[misplaced(ItemKind::Impl, "impl Shelf")],
    );
    assert_errors(
        &[(
            "tokens.lr",
            &[tokens, "record «Shelf» { string title }\n", &marked].concat(),
        )],
        &[
            misplaced(ItemKind::Record, "Shelf"),
            misplaced(ItemKind::Impl, "impl Shelf"),
        ],
    );
    assert_no_errors(&[("lib/words.lr", &words), ("tokens.lr", tokens)]);
}

/// Like `F057` at each: what a page shows, keeps and saves is in a file of its kind, and the page's file
/// imports it.
#[test]
fn a_page_that_imports_what_its_file_does_not_take_has_no_error() {
    assert_no_errors(&[
        (
            "routes/cart/page.lr",
            concat!(
                "import { Cart } from \"~/lib/cart.store\"\n",
                "import { Total } from \"~/lib/total.component\"\n",
                "import { countItems } from \"~/lib/items.server\"\n",
                "page CartPage() uses Cart {\n",
                "  derived number items = await countItems()\n",
                "  <Total count=@{Cart.count} />\n",
                "  <button on:click=@{() => Cart.add()}>Add</button>\n",
                "  <p>@{items}</p>\n",
                "}\n",
            ),
        ),
        (
            "lib/cart.store.lr",
            "store Cart { mut number count = 0; function void add() { count += 1 } }\n",
        ),
        (
            "lib/total.component.lr",
            "component Total(number count) { <p>@{count}</p> }\n",
        ),
        (
            "lib/items.server.lr",
            concat!(
                "tag Items\n",
                "@public\n",
                "@reads(Items)\n",
                "expose function number countItems() { return db.items.count()? }\n",
            ),
        ),
        (
            "db/items.lr",
            "import { Items } from \"~/lib/items.server\"\n@reads(Items)\nfunction number count() { return 0 }\n",
        ),
    ]);
}

/// Like `F058`: the second one is a component, stands in a folder of its own, or has another kind.
#[test]
fn one_page_and_one_layout_in_each_file_have_no_error() {
    assert_no_errors(&[(
        "routes/page.lr",
        concat!(
            "page Home() { <h1>Home</h1>\n  <About />\n}\n",
            "component About() { <h2>About</h2> }\n",
        ),
    )]);
    assert_no_errors(&[
        ("routes/page.lr", "page Home() { <h1>Home</h1> }\n"),
        ("routes/about/page.lr", "page About() { <h1>About</h1> }\n"),
        ("routes/not-found.lr", "page Lost() { <h1>Lost</h1> }\n"),
        ("routes/forbidden.lr", "page Refused() { <h1>No</h1> }\n"),
        (
            "routes/layout.lr",
            concat!(
                "layout Frame(Markup children) { <Wide>@{children}</Wide> }\n",
                "component Wide(Markup children) { <main>@{children}</main> }\n",
            ),
        ),
        (
            "routes/about/layout.lr",
            "layout Narrow(Markup children) { <div>@{children}</div> }\n",
        ),
    ]);
}

/// Like `F058`: what the second block would hold is in the first.
#[test]
fn one_config_and_one_tokens_block_with_every_setting_have_no_error() {
    assert_no_errors(&[
        (
            "app.config.lr",
            concat!(
                "config {\n",
                "  redirects { \"/old\": \"/new\" }\n",
                "  env { @masked string stripeKey; public string region }\n",
                "}\n",
            ),
        ),
        (
            "tokens.lr",
            concat!(
                "tokens {\n",
                "  color { ink: \"black\"; paper: \"white\" }\n",
                "  size { gap: 4px }\n",
                "}\n",
                "theme Dark { color { ink: \"white\"; paper: \"black\" } }\n",
                "theme Dim { color { ink: \"gray\" } }\n",
            ),
        ),
    ]);
}

/// Like `F059`: the declaration is there, however it's written and wherever in the file it stands.
#[test]
fn a_file_with_the_declaration_it_must_have_has_no_error() {
    let mut with = 0;
    for file in FILES.map(File::of) {
        let Some(must) = file.must else { continue };
        let the_one = Declaration::of(must).written;
        let others: String = [ItemKind::Component, ItemKind::Function, ItemKind::Record]
            .into_iter()
            .filter(|&kind| file.takes(kind))
            .map(|kind| Declaration::of(kind).written)
            .collect();
        for text in [
            String::from(the_one),
            String::from(the_one.trim_end()),
            format!("<!-- What it's for. -->\n\n\n{the_one}"),
            format!("\u{feff}{}", the_one.replace('\n', "\r\n")),
            format!("{others}{the_one}"),
            format!("{the_one}{others}"),
        ] {
            println!("{}:\n{text}", file.path);
            assert_no_errors(&[(file.path, &text)]);
        }
        with += 1;
    }
    assert_eq!(with, 5);
}

#[test]
fn a_page_or_a_layout_with_parts_of_every_kind_in_its_head_is_the_one_its_file_must_have() {
    let viewer = (
        "lib/viewer.server.lr",
        "record Viewer { string id }\n@provides\nfunction Viewer viewer() { return Viewer { id: \"a\" } }\n",
    );
    let text = "<p>a</p>";
    for (path, head, body) in [
        ("routes/blog/[slug]/page.lr", "page Post(string slug)", text),
        (
            "routes/docs/[...path]/page.lr",
            "page Docs(List<string> path)",
            text,
        ),
        ("routes/inbox/page.lr", "page Inbox() requires Viewer", text),
        (
            "routes/inbox/not-found.lr",
            "page NoMail() requires Viewer",
            text,
        ),
        (
            "routes/inbox/layout.lr",
            "layout Mail(Markup children) requires Viewer",
            "<main>@{children}</main>",
        ),
    ] {
        println!("{path}: {head}");
        let file =
            format!("import {{ Viewer }} from \"~/lib/viewer.server\"\n{head} {{\n  {body}\n}}\n");
        assert_no_errors(&[viewer, (path, &file)]);
    }
}

/// Like `F059`: "If the file is for something else, give it another name." What isn't there for a page needs
/// none.
#[test]
fn a_component_or_a_function_beside_the_pages_in_routes_needs_no_page() {
    assert_no_errors(&[
        (
            "routes/shop/card.component.lr",
            "component Card() { <p>card</p> }\n",
        ),
        (
            "routes/shop/prices.lr",
            "function number twice(number n) { return n + n }\n",
        ),
        ("routes/shop/pages.lr", "number perPage = 20\n"),
        ("routes/shop/my-page.lr", "number perPage = 20\n"),
        (
            "routes/shop/page.test.lr",
            "test \"adds\" { assert 1 + 1 == 2 }\n",
        ),
    ]);
}

/// Like `F060`: `expose` in a server file, `export` in a server, a client and a worker file, before one
/// function of several, and each imported from another file.
#[test]
fn export_and_expose_in_the_files_that_take_them_have_no_error() {
    let private = "function number once(number n) { return n }\n";
    let exported = "export function number twice(number n) { return once(n) + once(n) }\n";
    let exposed =
        "@public\nexpose function number thrice(number n) { return once(n) + twice(n) }\n";
    for (path, import, text) in [
        (
            "lib/a.server.lr",
            "import { twice, thrice } from \"~/lib/a.server\"\n",
            [private, exported, exposed].concat(),
        ),
        (
            "lib/a.store.server.lr",
            "import { twice, thrice } from \"~/lib/a.store.server\"\n",
            [exposed, exported, private].concat(),
        ),
        (
            "routes/api/route.server.lr",
            "import { twice, thrice } from \"~/routes/api/route.server\"\n",
            [exported, private, exposed].concat(),
        ),
        (
            "lib/a.client.lr",
            "import { twice } from \"~/lib/a.client\"\n",
            [private, exported].concat(),
        ),
        (
            "lib/a.worker.lr",
            "import { twice } from \"~/lib/a.worker\"\n",
            [exported, private].concat(),
        ),
    ] {
        println!("{path}:\n{text}");
        assert_no_errors(&[(path, &text), ("lib/b.lr", import)]);
    }
}

/// Like `F060`: the same declarations with no word, which other files import all the same.
#[test]
fn what_a_file_shares_with_no_word_is_imported_with_no_error() {
    let types = "record Todo { string title }\nunion Color = Red | Blue\n";
    let code = "number limit = 3\nfunction number twice(number n) { return n + n }\n";
    for (path, import, text) in [
        (
            "lib/a.lr",
            "Todo, Color, limit, twice",
            [types, code].concat(),
        ),
        (
            "lib/a.component.lr",
            "Card, Todo, Color, limit, twice",
            ["component Card() { <p>card</p> }\n", types, code].concat(),
        ),
        (
            "lib/a.store.lr",
            "Cart, Todo, Color, limit, twice",
            [types, code, "store Cart { mut number count = 0 }\n"].concat(),
        ),
        (
            "lib/a.content.lr",
            "Post",
            String::from("collection Post from \"content/blog/*.md\" { string title }\n"),
        ),
        (
            "db/a.lr",
            "Todo, Color, Todos",
            format!("{types}tag Todos\n"),
        ),
        (
            "lib/a.server.lr",
            "Todo, Color, Todos",
            format!("{types}tag Todos\n"),
        ),
        ("lib/a.client.lr", "Todo, Color", String::from(types)),
        ("lib/a.worker.lr", "Todo, Color", String::from(types)),
    ] {
        println!("{path}:\n{text}");
        let from = path.trim_end_matches(".lr");
        let importing = format!("import {{ {import} }} from \"~/{from}\"\n");
        assert_no_errors(&[(path, &text), ("lib/b.lr", &importing)]);
    }
}

/// Like `F060`: the words in a comment, a string and a page's text share nothing.
#[test]
fn the_words_in_a_comment_a_string_or_text_have_no_error() {
    assert_no_errors(&[
        (
            "lib/a.lr",
            concat!(
                "<!-- export function void old() { } -->\n",
                "string note = \"export function\"\n",
                "string code = \"\"\"\n  expose function number size() { return 1 }\n  \"\"\"\n",
            ),
        ),
        (
            "routes/page.lr",
            concat!(
                "page Home() {\n",
                "  <p>export your data</p>\n",
                "  <p>\n    export function\n    expose the film\n  </p>\n",
                "}\n",
            ),
        ),
    ]);
}
