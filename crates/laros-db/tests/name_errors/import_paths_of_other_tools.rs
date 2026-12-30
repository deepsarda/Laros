//! How a path from the top folder of a project starts in other tools: `@/lib/b` in Next.js, `~lib/b` in some others,
//! `/lib/b` in Vite. Laros has `~/lib/b` alone (Language specification → Modules → Imports, rule 2).

use laros_diagnostics::messages::{F002, F024};

use crate::{Expected, assert_errors, assert_no_errors, error};

/// The file that each path here means.
const B: (&str, &str) = (
    "lib/b.lr",
    "record Shape { number size }\nfunction number area(Shape shape) { return shape.size }\n",
);

/// `laros fix` writes the path that Laros has.
fn other_start(right: &'static str) -> Expected {
    error(F002::OtherStart { right }).rewritten_as(&format!("\"{right}\""))
}

/// No edit: only the author knows whether the file is one of the code or one that the site has.
fn from_the_site(found: &'static str, right: &'static str) -> Expected {
    error(F002::FromTheSite { found, right })
}

/// The names count as declared, so what uses them has no error of its own.
#[test]
fn a_path_from_the_top_folder_starts_with_a_tilde_and_a_slash() {
    let using = "function number f(Shape shape) { return area(shape) }\n";
    let file = |path: &str| format!("import {{ Shape, area }} from {path}\n{using}");
    let (next, bare, vite) = (
        file("«\"@/lib/b\"»"),
        file("«\"~lib/b\"»"),
        file("«\"/lib/b\"»"),
    );
    let right = "~/lib/b";
    assert_errors(
        &[
            B,
            ("ui/next.lr", &next),
            ("ui/bare.lr", &bare),
            ("ui/vite.lr", &vite),
        ],
        &[
            other_start(right),
            other_start(right),
            from_the_site("/lib/b", right),
        ],
    );
    assert_no_errors(&[B, ("ui/a.lr", &file("\"~/lib/b\""))]);
}

/// Whatever form the import has, and also where the file isn't there.
#[test]
fn every_form_of_an_import_says_how_its_path_starts() {
    assert_errors(
        &[(
            "ui/a.component.lr",
            concat!(
                "import logo from «\"@/images/logo.png\"»\n",
                "import * as shapes from «\"@/lib/shapes\"»\n",
                "import photo from «\"/photo.jpg\"»\n",
                "component A() { <p><img src=@{logo} alt=\"\" /><img src=@{photo} alt=\"\" />@{shapes.count()}</p> }\n",
            ),
        )],
        &[
            other_start("~/images/logo.png"),
            other_start("~/lib/shapes"),
            from_the_site("/photo.jpg", "~/photo.jpg"),
        ],
    );
}

/// A file of `static/` has its address and no import.
#[test]
fn a_file_of_the_site_is_used_by_its_address() {
    assert_errors(
        &[
            (
                "ui/a.component.lr",
                "import mark from «\"/vite.svg\"»\ncomponent A() { <img src=@{mark} alt=\"\" /> }\n",
            ),
            ("static/vite.svg", "<svg></svg>"),
        ],
        &[from_the_site("/vite.svg", "~/vite.svg")],
    );
    assert_no_errors(&[
        (
            "ui/a.component.lr",
            "component A() { <img src=\"/vite.svg\" alt=\"\" /> }\n",
        ),
        ("static/vite.svg", "<svg></svg>"),
    ]);
}

/// What Laros can't bring in from any path is the one error, since another start wouldn't help.
#[test]
fn a_file_that_cannot_be_imported_says_so_and_not_how_its_path_starts() {
    assert_errors(
        &[
            ("ui/a.lr", "import prices from «\"@/lib/prices.json\"»\n"),
            ("lib/prices.json", "{}"),
        ],
        &[error(F024::Json {})],
    );
}

/// The `@` of a scope has a name behind it.
#[test]
fn a_package_with_a_scope_is_no_path_of_the_project() {
    assert_no_errors(&[(
        "ui/a.lr",
        concat!(
            "import { loadStripe } from \"@stripe/stripe-js\"\n",
            "import { pure } from \"@stripe/stripe-js/pure\"\n",
            "import Stripe from \"stripe\"\n",
            "function void f() { loadStripe(pure, Stripe) }\n",
        ),
    )]);
}
