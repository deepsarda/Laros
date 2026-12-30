//! A provided value or a store "can be read only where its clause is written": in the body of that declaration, and
//! in the functions and lambdas declared inside.

use laros_diagnostics::Message;
use laros_diagnostics::messages::T033;

use super::{COMPONENT, DATABASE, LAYOUT, LIBRARY, PAGE, SERVER, assert_errors};

fn visitor_read(place: &str) -> Vec<Message> {
    let value = "Viewer";
    vec![T033::VisitorRead { place, value }.into()]
}

fn read_in(function: &str, value: &str) -> Vec<Message> {
    vec![T033::ReadInAHelper { function, value }.into()]
}

/// "A page, a layout or a component never reads a value from an identity provider, like `Viewer`. On a page or a
/// layout, `requires Viewer` only gates."
#[test]
fn a_page_a_layout_or_a_component_never_reads_the_visitor() {
    assert_errors(vec![
        (
            PAGE,
            "page CartPage() requires Viewer { <p>@{«Viewer».name}</p> }",
            visitor_read("page"),
        ),
        (
            PAGE,
            "page CartPage() { <p>@{«Viewer».name}</p> }",
            visitor_read("page"),
        ),
        (
            LAYOUT,
            "layout ShopLayout(Markup children) requires Viewer { <main><p>@{«Viewer».name}</p>@{children}</main> }",
            visitor_read("layout"),
        ),
        (
            COMPONENT,
            "component Badge() { <p>@{«Viewer».name}</p> }",
            visitor_read("component"),
        ),
        // The type of a prop, of an item and in a pattern.
        (
            COMPONENT,
            "component Badge(Viewer viewer) { <p>@{viewer.name}</p> }",
            vec![],
        ),
        (
            COMPONENT,
            "component Badge(List<Viewer> viewers) { <ul>@for (Viewer viewer of viewers; key viewer.userId) { <li>@{viewer.name}</li> }</ul> }",
            vec![],
        ),
        (
            COMPONENT,
            "component Badge(Viewer? viewer) { match (viewer) { Viewer v => <p>@{v.name}</p>; null => <p>Hello</p> } }",
            vec![],
        ),
    ]);
}

/// "The one provided value of that type in scope" (Language specification → Expressions → Type names as values), where
/// the name of any other type is no value.
#[test]
fn the_name_of_a_provided_type_stands_for_its_whole_value() {
    assert_errors(vec![
        (
            SERVER,
            "\
function string greet(Viewer viewer) { return viewer.name }
expose function string greeting() requires Viewer { return greet(Viewer) }",
            vec![],
        ),
        (
            SERVER,
            "@public\nexpose function string greeting() uses Viewer? { return if (Viewer != null) Viewer.name else \"\" }",
            vec![],
        ),
        (
            SERVER,
            "@public\nexpose function string greeting() uses Viewer? { return match (Viewer) { null => \"\"; Viewer v => v.name } }",
            vec![],
        ),
        // A test provides it itself.
        (
            SERVER,
            "test \"signed in\" { provide Viewer { userId: UserId(\"u_1\"), name: \"Asha\" }; assert Viewer.name == \"Asha\" }",
            vec![],
        ),
        // An attribute names a type, or what is counted by.
        (
            SERVER,
            "@actsFor(UserId)\nexpose function string close(UserId user) requires Admin { return user.value }",
            vec![],
        ),
        (
            SERVER,
            "@rateLimit(5 per 1m, by: Viewer)\nexpose function string greeting() requires Viewer { return Viewer.name }",
            vec![],
        ),
    ]);
}

#[test]
fn what_can_have_a_clause_has_one_for_each_value_it_reads() {
    let always_there = |value| {
        let uses = format!("uses {value}");
        vec![T033::ClauseMissing { value, uses }.into()]
    };
    let can_be_refused = |value| {
        let error = T033::ClauseMissingGate {
            value,
            requires: format!("requires {value}"),
            uses: format!("uses {value}?"),
        };
        vec![error.into()]
    };
    let may_be_missing = |value| {
        let uses = format!("uses {value}?");
        vec![T033::ClauseMissingMaybe { value, uses }.into()]
    };
    assert_errors(vec![
        (
            COMPONENT,
            "component Badge() { <p>@{if («Theme».dark) \"Dark\" else \"Light\"}</p> }",
            always_there("Theme"),
        ),
        (
            COMPONENT,
            "component Badge() { <button on:click=@{() => «Theme».toggle()}>Dark</button> }",
            always_there("Theme"),
        ),
        // A function inside may read what the component does, so the clause is the component's.
        (
            COMPONENT,
            "\
component Badge() {
  function string mode() { return if («Theme».dark) \"Dark\" else \"Light\" }
  <p>@{mode()}</p>
}",
            always_there("Theme"),
        ),
        (
            PAGE,
            "page CartPage() { <p>@{if («Rollout».newCheckout) \"New\" else \"Old\"}</p> }",
            always_there("Rollout"),
        ),
        (
            SERVER,
            "@public\nexpose function string greeting() { return «Viewer».name }",
            can_be_refused("Viewer"),
        ),
        (
            SERVER,
            "@public\nexpose function number level() { return «Admin».level }",
            can_be_refused("Admin"),
        ),
        (
            SERVER,
            "@public\nexpose function boolean isEmpty() { return «Cart» == null }",
            may_be_missing("Cart"),
        ),
        (
            PAGE,
            "page CartPage() { <p>@{if («Cart» == null) \"Empty\" else \"Full\"}</p> }",
            may_be_missing("Cart"),
        ),
        (
            COMPONENT,
            "component Badge() uses Theme { <button on:click=@{() => Theme.toggle()}>Dark</button> }",
            vec![],
        ),
        (
            COMPONENT,
            "\
component Badge() uses Theme {
  function string mode() { return if (Theme.dark) \"Dark\" else \"Light\" }
  <p>@{mode()}</p>
}",
            vec![],
        ),
        // A tag puts the store there and reads nothing.
        (
            COMPONENT,
            "component Badge() { <Theme dark=@{true}><p>Hello</p></Theme> }",
            vec![],
        ),
        (
            SERVER,
            "expose function List<UserId> others(List<UserId> all) requires Viewer { return all.filter((UserId id) => id != Viewer.userId) }",
            vec![],
        ),
        (
            SERVER,
            "expose function string mine() requires Admin uses Viewer?, Rollout { return \"@{Admin.level} @{Viewer?.name ?? \"\"} @{if (Rollout.newCheckout) \"new\" else \"old\"}\" }",
            vec![],
        ),
    ]);
}

/// What's written there already stays, and the new value goes behind it: a function has one `requires` and one `uses`.
#[test]
fn a_value_goes_into_the_clause_that_is_there() {
    let visitor = |uses| -> Vec<Message> {
        let error = T033::ClauseMissingGate {
            value: "Viewer",
            requires: "requires Admin, Viewer",
            uses,
        };
        vec![error.into()]
    };
    let store = |uses| -> Vec<Message> {
        let value = "Theme";
        vec![T033::ClauseMissing { value, uses }.into()]
    };
    let cart = |uses| -> Vec<Message> {
        let value = "Cart";
        vec![T033::ClauseMissingMaybe { value, uses }.into()]
    };
    assert_errors(vec![
        (
            SERVER,
            "expose function string mine() requires Admin { return «Viewer».name }",
            visitor("uses Viewer?"),
        ),
        (
            SERVER,
            "expose function string mine() requires Admin uses Cart? { return «Viewer».name }",
            visitor("uses Cart?, Viewer?"),
        ),
        (
            SERVER,
            "expose function boolean isEmpty() requires Admin uses Rollout { return «Cart» == null }",
            cart("uses Rollout, Cart?"),
        ),
        (
            COMPONENT,
            "component Badge() uses Location { <p>@{if («Theme».dark) Location.path else \"\"}</p> }",
            store("uses Location, Theme"),
        ),
        // Each thing that the help says.
        (
            SERVER,
            "expose function string mine() requires Admin, Viewer { return Viewer.name }",
            vec![],
        ),
        (
            SERVER,
            "expose function string mine() requires Admin uses Cart?, Viewer? { return Viewer?.name ?? \"\" }",
            vec![],
        ),
        (
            SERVER,
            "expose function boolean isEmpty() requires Admin uses Rollout, Cart? { return Cart == null }",
            vec![],
        ),
        (
            COMPONENT,
            "component Badge() uses Location, Theme { <p>@{if (Theme.dark) Location.path else \"\"}</p> }",
            vec![],
        ),
    ]);
}

/// "A helper function can't write one, whether it's private, `export`ed or in an ordinary file. Neither can a `db/`
/// function, a `@validate` method, a store or a lambda."
#[test]
fn a_function_that_cannot_have_a_clause_takes_the_value_as_a_parameter() {
    assert_errors(vec![
        (
            SERVER,
            "function string greeting() { return «Viewer».name }",
            read_in("greeting", "Viewer"),
        ),
        (
            SERVER,
            "export function boolean isEmpty() { return «Cart» == null }",
            read_in("isEmpty", "Cart"),
        ),
        (
            SERVER,
            "function List<string> greetings(List<string> words) { return words.map((string word) => \"@{word}, @{«Viewer».name}\") }",
            read_in("greetings", "Viewer"),
        ),
        // Like a hook in React.
        (
            LIBRARY,
            "function string mode() { return if («Theme».dark) \"dark\" else \"light\" }",
            read_in("mode", "Theme"),
        ),
        (
            DATABASE,
            "tag Orders\n\n@reads(Orders)\nfunction List<string> mine() { return [«Viewer».name] }",
            read_in("mine", "Viewer"),
        ),
        (
            SERVER,
            "\
record Order {
  string name
}

impl Order {
  @validate
  function List<FieldError> isMine() {
    return if (self.name != «Viewer».name) [FieldError { field: name, message: \"Write your own name\" }] else []
  }
}",
            read_in("isMine", "Viewer"),
        ),
        (
            "ui/basket.store.lr",
            "store Basket { mut number count = 0; function void add() { if («Theme».dark) { count += 1 } } }",
            read_in("add", "Theme"),
        ),
        (
            SERVER,
            "function string greeting(Viewer viewer) { return viewer.name }",
            vec![],
        ),
        (
            SERVER,
            "function boolean isEmpty(Cart? cart) { return cart == null }",
            vec![],
        ),
        // One that code builds isn't the provided one.
        (
            SERVER,
            "function Viewer guest(UserId id) { return Viewer { userId: id, name: \"Guest\" } }",
            vec![],
        ),
        (
            LIBRARY,
            "function string mode(boolean dark) { return if (dark) \"dark\" else \"light\" }",
            vec![],
        ),
    ]);
}
