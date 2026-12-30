//! The fields of `head { … }` (API reference → 13.2 The head and the document): what each one takes, in a page and in a
//! layout, and one with a slip in its name.

use laros_diagnostics::messages::{T010, T015, T040, T042};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

const PAGE: InProject<'static> = InProject {
    path: "routes/tea/[name]/page.lr",
    item: "Tea",
    before: "\
import hero from \"./hero.png\"
record Article { string headline }
page Tea(string? name) {
  head {",
    after: "  }\n  <p>Hi</p>\n}",
    beside: &[("routes/tea/[name]/hero.png", "")],
    without_a_type: &[],
};

const LAYOUT: InProject<'static> = InProject {
    path: "routes/layout.lr",
    item: "Shop",
    before: "layout Shop(Markup children) {\n  head {",
    after: "  }\n  <main>@{children}</main>\n}",
    beside: &[],
    without_a_type: &[],
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn near(name: &'static str, near: &'static str) -> Says {
    let callee = "head";
    T015::NearArgName { callee, name, near }.into()
}

fn unknown(name: &'static str, left: &'static str) -> Says {
    let callee = "head";
    T015::UnknownArgName { callee, name, left }.into()
}

/// "A field whose value is `null` writes nothing", so one that may be `null` fits everywhere.
#[test]
fn each_field_of_a_page_takes_the_type_of_its_row() {
    PAGE.assert_types(&[
        ("title: \"Tea\"", &["\"Tea\": string"]),
        ("title: name", &["name: string?"]),
        ("description: name", &["name: string?"]),
        ("image: hero", &["hero: ImageAsset"]),
        (
            "image: Url(\"https://tea.example/hero.png\")",
            &[
                "\"https://tea.example/hero.png\": Url",
                "Url(\"https://tea.example/hero.png\"): Url",
            ],
        ),
        (
            "canonical: \"/tea/@{name ?? \"all\"}\"",
            &[
                "name: string?",
                "\"all\": string",
                "name ?? \"all\": string",
                "\"/tea/@{name ?? \"all\"}\": Link?",
            ],
        ),
        (
            "structuredData: Article { headline: \"Tea\" }",
            &["\"Tea\": string", "Article { headline: \"Tea\" }: Article"],
        ),
        (
            "structuredData: [Article { headline: \"Tea\" }]",
            &[
                "\"Tea\": string",
                "Article { headline: \"Tea\" }: Article",
                "[Article { headline: \"Tea\" }]: List<Article>",
            ],
        ),
    ]);
    PAGE.assert_mistakes(vec![
        ("title: «5»", mismatch("number", "string?"), "title: null"),
        (
            "description: «[\"Tea\"]»",
            mismatch("List<string>", "string?"),
            "description: null",
        ),
        (
            "image: «\"/hero.png\"»",
            T040::PathForUrl { path: "/hero.png" }.into(),
            "image: null",
        ),
        (
            "canonical: «3»",
            mismatch("number", "Link?"),
            "canonical: null",
        ),
        (
            "structuredData: «(string a) => a»",
            T042::Json {
                what: "A function",
                verb: "written as JSON",
            }
            .into(),
            "structuredData: null",
        ),
    ]);
}

/// An `href` takes a `Link` or an imported picture, and a text in quotes is a `Link` there, also as what a block gives.
#[test]
fn the_address_of_a_link_may_come_from_an_arm_or_a_branch() {
    PAGE.assert_right(&[
        "link(rel: Icon, href: match (name) { null => \"/a.svg\"; _ => \"/b.svg\" })",
        "link(rel: Icon, href: match (name) { null => { \"/a.svg\" }; _ => \"/b.svg\" })",
        "link(rel: Icon, href: if (name == null) { \"/a.svg\" } else { \"/b.svg\" })",
    ]);
}

/// "`string`; in a layout, also `(string page) => string`": a layout's function wraps the title of each page below it.
#[test]
fn only_the_title_of_a_layout_takes_a_function() {
    LAYOUT.assert_types(&[
        ("title: \"Shop\"", &["\"Shop\": string", "children: Markup"]),
        (
            "title: (string page) => \"@{page} · Shop\"",
            &[
                "page: string",
                "\"@{page} · Shop\": string",
                "(string page) => \"@{page} · Shop\": (string) => string",
                "children: Markup",
            ],
        ),
    ]);
    LAYOUT.assert_mistakes(vec![
        (
            "title: (string page) => «5»",
            T010::NumberForText {}.into(),
            "title: (string page) => page",
        ),
        ("title: «5»", mismatch("number", "string?"), "title: null"),
    ]);
    PAGE.assert_mistakes(vec![(
        "title: «(string page) => \"Tea\"»",
        mismatch("(string) => string", "string?"),
        "title: \"Tea\"",
    )]);
}

#[test]
fn a_misspelled_field_names_the_right_one_and_an_unknown_one_all_that_are_left() {
    PAGE.assert_mended(vec![
        ("«titel»: \"Tea\"", near("titel", "title"), "title: \"Tea\""),
        (
            "title: \"Tea\"\n«structredData»: Article { headline: \"Tea\" }",
            near("structredData", "structuredData"),
            "title: \"Tea\"\nstructuredData: Article { headline: \"Tea\" }",
        ),
    ]);
    // A layout has every field of a page.
    LAYOUT.assert_mended(vec![(
        "«descripton»: \"Tea and more\"",
        near("descripton", "description"),
        "description: \"Tea and more\"",
    )]);
    PAGE.assert_mistakes(vec![
        (
            "«author»: \"Mira\"",
            unknown(
                "author",
                "`title:`, `description:`, `image:`, `canonical:` and `structuredData:`",
            ),
            "meta(name: \"author\", content: \"Mira\")",
        ),
        // The one that it's nearly the name of is there already.
        (
            "title: \"Tea\"\n«titel»: \"Tea\"",
            unknown(
                "titel",
                "`description:`, `image:`, `canonical:` and `structuredData:`",
            ),
            "title: \"Tea\"\ndescription: \"Tea\"",
        ),
    ]);
    // Its `title` may be a function too, and is one field all the same.
    LAYOUT.assert_mistakes(vec![(
        "«author»: \"Mira\"",
        unknown(
            "author",
            "`title:`, `description:`, `image:`, `canonical:` and `structuredData:`",
        ),
        "meta(name: \"author\", content: \"Mira\")",
    )]);
}
