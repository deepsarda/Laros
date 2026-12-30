//! What `requires` and `uses` may name, by the declaration they stand on and by the provider of the value.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{S207, T033};

use super::{COMPONENT, FILES, LAYOUT, PAGE, SERVER, assert_errors};
use crate::rows_in_a_project::InProject;

fn visitor_on(place: &str) -> Vec<Message> {
    let value = "Viewer";
    vec![T033::VisitorOnAPage { place, value }.into()]
}

fn visitor_on_a_component(value: &str) -> Vec<Message> {
    vec![T033::VisitorOnAComponent { value }.into()]
}

fn may_be_missing(value: &str) -> Vec<Message> {
    let requires = format!("requires {value}");
    vec![T033::MayBeMissing { value, requires }.into()]
}

fn may_be_missing_and_turns_nobody_away(value: &str) -> Vec<Message> {
    vec![T033::MayBeMissingNoGate { value }.into()]
}

fn always_there(value: &str) -> Vec<Message> {
    vec![T033::AlwaysThere { value }.into()]
}

/// `uses`, rule 5: "On a page, a layout or a component, `uses` reads a store, or a provided value that never turns
/// anyone away, like `Location`. It can't name an identity value there."
#[test]
fn uses_never_names_the_visitor_on_a_page_a_layout_or_a_component() {
    assert_errors(vec![
        (
            PAGE,
            "page CartPage() uses «Viewer?» { <p>Your cart</p> }",
            visitor_on("page"),
        ),
        // Reading it is no second mistake.
        (
            PAGE,
            "page CartPage() uses «Viewer?» { if (Viewer != null) { <p>@{Viewer.name}</p> } }",
            visitor_on("page"),
        ),
        // `uses Viewer?` would be no better.
        (
            PAGE,
            "page CartPage() uses «Viewer» { <p>Your cart</p> }",
            visitor_on("page"),
        ),
        (
            LAYOUT,
            "layout ShopLayout(Markup children) uses «Viewer?» { <main>@{children}</main> }",
            visitor_on("layout"),
        ),
        (
            COMPONENT,
            "component Badge() uses «Viewer?» { <p>Hello</p> }",
            visitor_on_a_component("Viewer"),
        ),
        (
            COMPONENT,
            "component Badge() uses «Viewer?» { if (Viewer != null) { <p>@{Viewer.name}</p> } }",
            visitor_on_a_component("Viewer"),
        ),
        // Its provider turns callers away by who they are.
        (
            COMPONENT,
            "component Badge() uses «Admin?» { if (Admin != null) { <a href=\"/admin\">Admin</a> } }",
            visitor_on_a_component("Admin"),
        ),
        // What the help says, and values that turn nobody away.
        (
            PAGE,
            "page CartPage() requires Viewer { <p>Your cart</p> }",
            vec![],
        ),
        (
            LAYOUT,
            "layout ShopLayout(Markup children) requires Viewer { <main>@{children}</main> }",
            vec![],
        ),
        (
            COMPONENT,
            "\
component Badge() {
  Async<Viewer?> me = getMe()
  match (me) {
    Pending => <span>Account</span>
    Failed(e) => raise e
    Done(Viewer v) => <p>Hi, @{v.name}</p>
    Done(null) => <a href=\"/\">Sign in</a>
  }
}",
            vec![],
        ),
        (
            PAGE,
            "page CartPage() uses Cart? { if (Cart != null) { <p>@{Cart.count}</p> } }",
            vec![],
        ),
        (
            PAGE,
            "page CartPage() uses Location { <p>@{Location.path}</p> }",
            vec![],
        ),
        (
            LAYOUT,
            "layout ShopLayout(Markup children) uses Rollout { <main class:new=@{Rollout.newCheckout}>@{children}</main> }",
            vec![],
        ),
        (
            COMPONENT,
            "component Badge() uses Theme { <p>@{if (Theme.dark) \"Dark\" else \"Light\"}</p> }",
            vec![],
        ),
        (
            PAGE,
            "page CartPage() requires Viewer uses Rollout, Cart? { <p>@{if (Rollout.newCheckout) \"New\" else \"Old\"}</p> }",
            vec![],
        ),
    ]);
}

/// `uses`, rule 6: "A `uses T?` value is tested like any nullable."
#[test]
fn a_cart_that_may_be_missing_is_a_nullable_on_a_page() {
    let on_a_page = InProject {
        path: PAGE,
        item: "CartPage",
        before: "import { Cart } from \"~/shop.server\"\npage CartPage() uses Cart? {",
        after: "}",
        beside: FILES,
        without_a_type: &[],
    };
    on_a_page.assert_types(&[
        (
            "if (Cart != null) { <p>@{Cart.count}</p> }",
            &[
                "Cart: Cart?",
                "null: Cart?",
                "Cart != null: boolean",
                "Cart: Cart",
                "Cart.count: number",
            ],
        ),
        (
            "<p>@{Cart?.count ?? 0}</p>",
            &[
                "Cart: Cart?",
                "Cart?.count: number?",
                "0: number",
                "Cart?.count ?? 0: number",
            ],
        ),
    ]);
}

/// `uses`, rule 3: "`uses T` without the `?` is a compile error when `T`'s provider can refuse." `requires`, rule 7:
/// where the provider only answers `null`, `requires` is no way out.
#[test]
fn uses_without_a_question_mark_names_only_what_is_always_there() {
    assert_errors(vec![
        (
            SERVER,
            "@public\nexpose function string greeting() uses «Viewer» { return \"Hello\" }",
            may_be_missing("Viewer"),
        ),
        // The `requires` that's there stays in the help.
        (
            SERVER,
            "expose function string greeting() requires Admin uses «Viewer» { return \"Hello\" }",
            vec![
                T033::MayBeMissing {
                    value: "Viewer",
                    requires: "requires Admin, Viewer",
                }
                .into(),
            ],
        ),
        // Reading it is no second mistake.
        (
            SERVER,
            "@public\nexpose function string greeting() uses «Viewer» { return Viewer.name }",
            may_be_missing("Viewer"),
        ),
        (
            SERVER,
            "@public\nexpose function number level() uses «Admin» { return Admin.level }",
            may_be_missing("Admin"),
        ),
        (
            SERVER,
            "@public\nexpose function number items() uses «Cart» { return Cart.count }",
            may_be_missing_and_turns_nobody_away("Cart"),
        ),
        (
            PAGE,
            "page CartPage() uses «Cart» { <p>@{Cart.count}</p> }",
            may_be_missing_and_turns_nobody_away("Cart"),
        ),
        (
            SERVER,
            "@public\nexpose function string greeting() uses Viewer? { return Viewer?.name ?? \"Hello\" }",
            vec![],
        ),
        (
            SERVER,
            "expose function string greeting() requires Viewer { return Viewer.name }",
            vec![],
        ),
        (
            SERVER,
            "expose function string greeting() requires Admin, Viewer { return Viewer.name }",
            vec![],
        ),
        (
            SERVER,
            "@public\nexpose function number level() uses Admin? { return Admin?.level ?? 0 }",
            vec![],
        ),
        (
            SERVER,
            "@public\nexpose function number items() uses Cart? { return Cart?.count ?? 0 }",
            vec![],
        ),
        (
            SERVER,
            "@public\nexpose function boolean isNew() uses Rollout { return Rollout.newCheckout }",
            vec![],
        ),
    ]);
}

/// `uses`, rule 4: "The `?` is there exactly when the value can be missing."
#[test]
fn uses_with_a_question_mark_names_nothing_that_is_always_there() {
    assert_errors(vec![
        (
            COMPONENT,
            "component Badge() uses «Theme?» { <p>Hello</p> }",
            always_there("Theme"),
        ),
        // Testing it is no second mistake.
        (
            COMPONENT,
            "component Badge() uses «Theme?» { <p>@{if (Theme != null && Theme.dark) \"Dark\" else \"Light\"}</p> }",
            always_there("Theme"),
        ),
        (
            SERVER,
            "@public\nexpose function boolean isNew() uses «Rollout?» { return Rollout?.newCheckout ?? false }",
            always_there("Rollout"),
        ),
    ]);
}

/// `requires`, rule 4: "Components can't use `requires`." `uses`, rule 2: "`requires T?` is a compile error for any
/// `T`", and "`uses` can't name an identity value" on a page or a layout, so the advice there is shorter.
#[test]
fn requires_stands_on_no_component_and_has_no_question_mark() {
    let value = "Viewer";
    assert_errors(vec![
        (
            COMPONENT,
            "component Badge() «requires Viewer» { <p>Hello</p> }",
            vec![S207::RequiresOnAComponent { value }.into()],
        ),
        (
            SERVER,
            "@public\nexpose function string greeting() requires «Viewer?» { return \"Hello\" }",
            vec![S207::RequiresMaybe { value }.into()],
        ),
        (
            PAGE,
            "page CartPage() requires «Viewer?» { <p>Your cart</p> }",
            vec![S207::RequiresMaybeOnAPage { value }.into()],
        ),
        (
            LAYOUT,
            "layout ShopLayout(Markup children) requires «Viewer?» { <main>@{children}</main> }",
            vec![S207::RequiresMaybeOnAPage { value }.into()],
        ),
    ]);
}
