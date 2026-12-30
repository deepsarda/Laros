//! `uses Location`: "The current address, for an active link in a menu or a section's highlight", with
//! `string Location.path` and `string? Location.hash` (API reference → 13.1 Going somewhere).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T014, T016, T033};

use super::{COMPONENT, LAYOUT, LIBRARY, PAGE, SERVER, assert_errors, assert_errors_beside};
use crate::rows_in_a_project::InProject;

const NAV_LINK: InProject<'static> = InProject {
    path: "ui/nav-link.component.lr",
    item: "NavLink",
    before: "component NavLink(Link href, string label, void jump(string id)) uses Location {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

const LOCATION: &str = "Location: Location";
const HASH: &str = "Location.hash: string?";

#[test]
fn its_path_is_a_text_and_its_hash_a_text_or_null() {
    NAV_LINK.assert_types(&[
        // The design's own example.
        (
            "<a href=@{href} aria-current=@{if (Location.path == href.text) \"page\" else null}>@{label}</a>",
            &[
                "href: Link",
                LOCATION,
                "Location.path: string",
                "href: Link",
                "href.text: string",
                "Location.path == href.text: boolean",
                "\"page\": string",
                "null: string?",
                "if (Location.path == href.text) \"page\" else null: string?",
                "label: string",
            ],
        ),
        (
            "derived string? part = Location.hash",
            &[LOCATION, HASH],
        ),
        (
            "<p>@{Location.hash ?? \"top\"}</p>",
            &[
                LOCATION,
                HASH,
                "\"top\": string",
                "Location.hash ?? \"top\": string",
            ],
        ),
        // In code that runs once, too.
        (
            "<button on:click=@{() => jump(Location.path)}>@{label}</button>",
            &[
                LOCATION,
                "Location.path: string",
                "jump(Location.path): void",
                "() => jump(Location.path): () => void",
                "label: string",
            ],
        ),
    ]);
}

#[test]
fn a_test_in_markup_says_that_there_is_a_hash() {
    NAV_LINK.assert_types(&[
        (
            "<p>@if (Location.hash is string) { <b>@{Location.hash.length}</b> }</p>",
            &[
                LOCATION,
                HASH,
                "Location.hash is string: boolean",
                LOCATION,
                "Location.hash: string",
                "Location.hash.length: number",
            ],
        ),
        (
            "if (Location.hash != null) { <p>@{Location.hash.length}</p> }",
            &[
                LOCATION,
                HASH,
                "null: string?",
                "Location.hash != null: boolean",
                LOCATION,
                "Location.hash: string",
                "Location.hash.length: number",
            ],
        ),
    ]);
}

#[test]
fn a_slip_in_a_member_and_a_hash_that_may_be_missing_are_errors() {
    let near = T014::Near {
        ty: "Location",
        name: "paht",
        near: "path",
    };
    let maybe_no_hash = T014::NullableReceiver {
        inner: "string",
        name: "length",
    };
    NAV_LINK.assert_mistakes(vec![
        (
            "<p>@{«Location.paht»}</p>",
            near.into(),
            "<p>@{Location.path}</p>",
        ),
        (
            "<p>@{«Location.hash.length»}</p>",
            maybe_no_hash.into(),
            "<p>@{Location.hash?.length ?? 0}</p>",
        ),
    ]);
}

/// A visitor can follow a link to another part of the page between the test and the click: it "changes on every
/// navigation".
#[test]
fn a_test_in_markup_says_nothing_about_the_hash_in_a_handler() {
    let ended = T016::NarrowingEndedByHandler {
        name: "Location.hash",
    };
    NAV_LINK.assert_mistakes(vec![(
        "if (Location.hash != null) { <button on:click=@{() => jump(«Location.hash»)}>Up</button> }",
        ended.into(),
        "match (Location.hash) {\n  null => nothing\n  string id => <button on:click=@{() => jump(id)}>Up</button>\n}",
    )]);
}

/// It's always there, and it's named like every other provided value (Language specification → Clauses → `uses`,
/// rules 1 and 4).
#[test]
fn it_needs_a_clause_and_has_no_question_mark() {
    let missing = || -> Vec<Message> {
        let (value, uses) = ("Location", "uses Location");
        vec![T033::ClauseMissing { value, uses }.into()]
    };
    let always_there = || -> Vec<Message> { vec![T033::AlwaysThere { value: "Location" }.into()] };
    let in_a_helper = T033::ReadInAHelper {
        function: "isHome",
        value: "Location",
    };
    assert_errors(vec![
        (
            COMPONENT,
            "component Badge() { <p>@{«Location».path}</p> }",
            missing(),
        ),
        (
            PAGE,
            "page CartPage() { <p>@{«Location».path}</p> }",
            missing(),
        ),
        (
            LAYOUT,
            "layout ShopLayout(Markup children) { <main id=@{«Location».hash}>@{children}</main> }",
            missing(),
        ),
        (
            COMPONENT,
            "component Badge() uses «Location?» { <p>Hello</p> }",
            always_there(),
        ),
        // Reading it is no second mistake.
        (
            COMPONENT,
            "component Badge() uses «Location?» { <p>@{Location?.path ?? \"\"}</p> }",
            always_there(),
        ),
        // Like a hook in React.
        (
            LIBRARY,
            "function boolean isHome() { return «Location».path == \"/\" }",
            vec![in_a_helper.into()],
        ),
        (
            COMPONENT,
            "component Badge() uses Location { <p>@{Location.path}</p> }",
            vec![],
        ),
        (
            PAGE,
            "page CartPage() uses Location { <p>@{Location.path}</p> }",
            vec![],
        ),
        (
            LAYOUT,
            "layout ShopLayout(Markup children) uses Location { <main id=@{Location.hash}>@{children}</main> }",
            vec![],
        ),
        (
            LIBRARY,
            "function boolean isHome(Location here) { return here.path == \"/\" }",
            vec![],
        ),
    ]);
}

/// "`uses Location` on a component, page or layout."
#[test]
fn a_function_on_the_server_has_none() {
    let only_shown =
        || -> Vec<Message> { vec![T033::OnlyWhereItsShown { value: "Location" }.into()] };
    assert_errors(vec![
        (
            SERVER,
            "@public\nexpose function string whereAmI() uses «Location» { return Location.path }",
            only_shown(),
        ),
        (
            SERVER,
            "@public\nexpose function string whereAmI() { return «Location».path }",
            only_shown(),
        ),
        (
            SERVER,
            "record Trial { boolean isOn }\n@provides\nfunction Trial trial() uses «Location» { return Trial { isOn: Location.path == \"/new\" } }",
            only_shown(),
        ),
        (
            SERVER,
            "@public\nexpose function string whereAmI(string path) { return path }",
            vec![],
        ),
    ]);
}

/// "A declaration of your own named `Location` hides it in its scope."
#[test]
fn a_declaration_with_its_name_hides_it() {
    let no_path = T014::NoSuchMember {
        ty: "Location",
        name: "path",
    };
    let store = "store Location { string city = \"Pune\" }\n";
    assert_errors_beside(
        &[("ui/location.store.lr", store)],
        |_| String::new(),
        vec![
            (
                COMPONENT,
                "record Location { string city }\ncomponent Badge(Location place) { <p>@{place.city}</p> }",
                vec![],
            ),
            (
                COMPONENT,
                "import { Location } from \"./location.store\"\ncomponent Badge() uses Location { <p>@{Location.city}</p> }",
                vec![],
            ),
            (
                COMPONENT,
                "import { Location } from \"./location.store\"\ncomponent Badge() uses Location { <p>@{«Location.path»}</p> }",
                vec![no_path.into()],
            ),
        ],
    );
}
