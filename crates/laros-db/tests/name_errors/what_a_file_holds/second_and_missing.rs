//! A file that must have a declaration has exactly one: "A `page.lr` file declares exactly one page, and
//! a `layout.lr` file exactly one layout" (Declarations → Components, pages and layouts → The body, rule
//! 6). A second one is an error at its word (`F058`), and a missing one an error at the file (`F059`;
//! Modules → File kinds).

use laros_base::ItemKind;
use laros_db::{LarosDb, front_end_diagnostics};
use laros_diagnostics::Code;
use laros_hir::FileKind;

use super::errors::missing;
use super::{DECLARATIONS, Declaration, FILES, File, TYPES_FILE};
use crate::{Expected, assert_errors, assert_errors_and_misnamed, assert_no_errors, error, fp};

/// `F058`, at the word of a second page or layout, where the first stands on `line`. Whether it's a page of
/// its own, a part of the first or the one to keep is for the author to say, so the edit isn't safe.
fn second(called: &str, line: usize, fix: &str) -> Expected {
    let message = format!("This file already has a {called}, on line {line}");
    error(Code::F058, &message, fix).rewritten_to_do("component")
}

const ANOTHER_PAGE: &str = "To make another page, put it in a `page.lr` in a folder of its own: \
    `routes/cart/page.lr` is `/cart`.\nIf it's only a part of a page, make it a component: write \
    `component` in place of `page`.";
/// A folder has one page for what it doesn't match, and one for whom it refuses, so another has no place
/// to go.
const ONE_OF_THEM: &str = "Keep one of them. If the other one is only a part of it, make that a \
    component: write `component` in place of `page`.";
const ANOTHER_LAYOUT: &str = "To use this one for some of your pages, put it in a `layout.lr` in \
    their folder, for example `routes/shop/layout.lr`.\nIf it's only a part of the first one, make it \
    a component: write `component` in place of `layout`.";

#[test]
fn a_second_page_of_a_file_is_an_error_at_its_word() {
    for (path, fix) in [
        ("routes/page.lr", ANOTHER_PAGE),
        ("routes/shop/[id]/page.lr", ANOTHER_PAGE),
        ("routes/not-found.lr", ONE_OF_THEM),
        ("routes/forbidden.lr", ONE_OF_THEM),
    ] {
        assert_errors(
            &[(
                path,
                concat!(
                    "component Card() { <p>card</p> }\n\n",
                    "page Home() {\n  <h1>Home</h1>\n}\n\n",
                    "«page» About() {\n  <h1>About</h1>\n}\n",
                ),
            )],
            &[second("page", 3, fix)],
        );
    }
}

#[test]
fn a_second_layout_of_a_file_is_an_error_at_its_word() {
    assert_errors(
        &[(
            "routes/shop/layout.lr",
            concat!(
                "layout Frame(Markup children) { <main>@{children}</main> }\n",
                "«layout» Wide(Markup children) { <div>@{children}</div> }\n",
            ),
        )],
        &[second("layout", 1, ANOTHER_LAYOUT)],
    );
}

/// Each one below the first is an error, and each names the first.
#[test]
fn a_third_page_of_a_file_is_an_error_beside_the_second() {
    assert_errors(
        &[(
            "routes/page.lr",
            concat!(
                "page Home() { <h1>Home</h1> }\n",
                "«page» About() { <h1>About</h1> }\n",
                "«page» Terms() { <h1>Terms</h1> }\n",
            ),
        )],
        &[
            second("page", 1, ANOTHER_PAGE),
            second("page", 1, ANOTHER_PAGE),
        ],
    );
}

/// The line is the one of the first one's word, not of what stands above it and belongs to it.
#[test]
fn the_line_of_the_first_page_is_the_one_that_says_page() {
    for (above, line) in [
        ("", 1),
        ("\n", 2),
        ("\r\n\r\n", 3),
        ("\u{feff}", 1),
        ("<!-- The first. -->\n", 2),
        ("<!-- The\n  first. --> ", 2),
        (
            "<!-- é 👋 -->\r\nimport { Visit } from \"~/lib/types\"\r\n",
            3,
        ),
        ("@shared\n", 2),
        ("@shared\n\n<!-- Why. -->\n", 4),
        ("string three = \"\"\"\n  a\n  \"\"\"\n", 4),
    ] {
        let text = format!(
            "{above}page Home() {{ <h1>Home</h1> }}\n«page» About() {{ <h1>About</h1> }}\n"
        );
        println!("{text}");
        assert_errors(
            &[TYPES_FILE, ("routes/page.lr", &text)],
            &[second("page", line, ANOTHER_PAGE)],
        );
    }
}

/// "Write `component` in place of `page`": the file is right then.
#[test]
fn a_second_one_written_as_a_component_leaves_no_error() {
    for (path, text) in [
        (
            "routes/page.lr",
            "page Home() { <h1>Home</h1> }\n«page» About() { <h1>About</h1> }\n",
        ),
        (
            "routes/not-found.lr",
            "page Lost() { <h1>Lost</h1> }\n«page» Help() { <p>Go back</p> }\n",
        ),
        (
            "routes/layout.lr",
            concat!(
                "layout Frame(Markup children) { <Wide>@{children}</Wide> }\n",
                "«layout» Wide(Markup children) { <div>@{children}</div> }\n",
            ),
        ),
    ] {
        let text = text.replace("«page»", "component");
        assert_no_errors(&[(path, &text.replace("«layout»", "component"))]);
    }
}

/// What a file may have, and needn't, it may have more than once.
#[test]
fn several_of_what_a_file_may_have_are_no_error() {
    assert_no_errors(&[
        (
            "routes/page.lr",
            concat!(
                "component Card() { <p>card</p> }\n",
                "component Row() { <Card /> }\n",
                "page Home() { <Row /> }\n",
            ),
        ),
        (
            "lib/shop.store.lr",
            "store Cart { mut number count = 0 }\nstore Wishes { mut number count = 0 }\n",
        ),
        (
            "lib/writing.content.lr",
            concat!(
                "collection Post from \"content/blog/*.md\" { string title }\n",
                "collection Note from \"content/notes/*.md\" { string title }\n",
            ),
        ),
        ("db/todos.lr", "tag Todos\ntag Lists\n"),
        (
            "tokens.lr",
            "theme Dark { color { ink: \"white\" } }\ntheme Dim { color { ink: \"gray\" } }\n",
        ),
    ]);
}

/// A file that lacks the declaration it must have, whatever else it holds: nothing, a comment, an
/// import, or one of each it may have.
#[test]
fn a_file_without_the_declaration_it_must_have_is_an_error_at_the_file() {
    for kind in FILES {
        let file = File::of(kind);
        let Some(must) = file.must else { continue };
        let others = DECLARATIONS
            .into_iter()
            .filter(|&kind| kind != must && file.takes(kind))
            .map(Declaration::of);
        let texts = [
            String::new(),
            String::from("\n\n"),
            String::from("<!-- Nothing yet. -->\n"),
            String::from("import { Visit } from \"~/lib/types\"\n"),
        ]
        .into_iter()
        .chain(others.map(|other| format!("{}{}", other.import, other.written)));
        for text in texts {
            println!("{}:\n{text}", file.path);
            assert_errors_and_misnamed(
                &[TYPES_FILE, (file.path, &text)],
                (file.path, &missing(kind)),
                &[],
            );
        }
    }
}

/// "To write it, for example: …": the file is right with the example, whatever stood there.
#[test]
fn the_example_of_what_a_file_lacks_is_one_that_leaves_no_error() {
    for kind in FILES {
        let file = File::of(kind);
        if file.must.is_none() {
            continue;
        }
        let mut db = LarosDb::default();
        db.set_file(fp(file.path), "");
        let errors = front_end_diagnostics(&db, db.laros_file(&fp(file.path)).expect("a file"));
        let [error] = &errors[..] else {
            panic!("one error in {}, not {errors:?}", file.path);
        };
        let fix = error.code.fix(&error.args);
        let example = fix.split('`').nth(1).expect("an example in backticks");
        assert_no_errors(&[(file.path, example)]);
    }
}

/// `tokens.lr` must have nothing, and neither must any file but the five.
#[test]
fn an_empty_file_that_must_have_nothing_has_no_error() {
    let mut without = 0;
    for file in FILES.map(File::of) {
        if file.must.is_none() {
            assert_no_errors(&[(file.path, "")]);
            assert_no_errors(&[(file.path, "<!-- Nothing yet. -->\n")]);
            without += 1;
        }
    }
    assert_eq!(without, FILES.len() - 5);
    assert_eq!(File::of(FileKind::Tokens).once, Some(ItemKind::Tokens));
}
