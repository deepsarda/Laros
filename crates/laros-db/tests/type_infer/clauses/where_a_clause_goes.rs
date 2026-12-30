//! Which declarations may write `requires` or `uses`, and which values a provider has to give for it.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{S209, T033};

use super::{COMPONENT, DATABASE, LIBRARY, PAGE, SERVER, assert_errors};

/// "A clause goes on these declarations and nowhere else. A helper function can't write one, whether it's private,
/// `export`ed or in an ordinary file. Neither can a `db/` function."
#[test]
fn a_helper_and_a_database_function_write_no_clause() {
    let not_here = |clause| -> Vec<Message> { vec![S209::ClauseNotHere { clause }.into()] };
    assert_errors(vec![
        (
            SERVER,
            "function string greeting() «requires Viewer» { return \"Hello\" }",
            not_here("requires"),
        ),
        (
            SERVER,
            "export function string greeting() «uses Viewer?» { return \"Hello\" }",
            not_here("uses"),
        ),
        // Whoever writes a clause reads the value too, and that's one mistake.
        (
            SERVER,
            "function string greeting() «requires Viewer» { return Viewer.name }",
            not_here("requires"),
        ),
        (
            LIBRARY,
            "function string mode() «uses Theme» { return if (Theme.dark) \"dark\" else \"light\" }",
            not_here("uses"),
        ),
        (
            DATABASE,
            "tag Orders\n\n@reads(Orders)\nfunction List<string> mine() «requires Viewer» { return [Viewer.name] }",
            not_here("requires"),
        ),
        (
            COMPONENT,
            "\
component Badge() uses Theme {
  function string mode() «uses Theme» { return if (Theme.dark) \"Dark\" else \"Light\" }
  <p>@{mode()}</p>
}",
            not_here("uses"),
        ),
        (
            SERVER,
            "expose function string greeting() requires Viewer { return Viewer.name }",
            vec![],
        ),
        (
            SERVER,
            "\
record Discount { number percent }
@provides
function Discount discount() uses Viewer? { return Discount { percent: if (Viewer == null) 0 else 5 } }",
            vec![],
        ),
        // A raw route has no `expose`.
        (
            "routes/api/me/route.server.lr",
            "@get\nfunction Response me(Request req) requires Viewer { return Response(200, body: Viewer.name) }",
            vec![],
        ),
        // "A `where` clause goes on any function."
        (
            LIBRARY,
            "function boolean isFirst<T>(T a, T b) where T is Comparable { return a.compare(b) < 0 }",
            vec![],
        ),
    ]);
}

/// `requires`, rule 7: "On any provider that can answer `null`, except the `@identity` one, `requires` is a compile
/// error."
#[test]
fn requires_names_only_what_a_provider_can_refuse() {
    let never_refuses = |function| -> Vec<Message> {
        let value = "Cart";
        vec![T033::NeverRefuses { function, value }.into()]
    };
    assert_errors(vec![
        (
            SERVER,
            "expose function number items() requires «Cart» { return Cart.count }",
            never_refuses("items"),
        ),
        (
            PAGE,
            "page CartPage() requires «Cart» { <p>Your cart</p> }",
            never_refuses("CartPage"),
        ),
        (
            SERVER,
            "expose function number items() requires Viewer, «Cart» { return Cart.count }",
            never_refuses("items"),
        ),
        // This `null` "means nobody is signed in".
        (
            SERVER,
            "expose function string greeting() requires Viewer { return Viewer.name }",
            vec![],
        ),
        // The provider returns a `Result` with a `Denial`.
        (
            SERVER,
            "expose function number level() requires Admin { return Admin.level }",
            vec![],
        ),
        (
            SERVER,
            "@public\nexpose function number items() uses Cart? { return Cart?.count ?? 0 }",
            vec![],
        ),
    ]);
}

/// `requires`, rule 6: "A clause that can't hold is a compile error. That's a clause no provider can fill."
#[test]
fn a_clause_names_what_some_provider_gives() {
    let nothing = |value| -> Vec<Message> { vec![T033::NothingProvides { value }.into()] };
    assert_errors(vec![
        (
            SERVER,
            "record Team { string name }\nexpose function string team() requires «Team» { return Team.name }",
            nothing("Team"),
        ),
        (
            SERVER,
            "record Team { string name }\n@public\nexpose function string team() uses «Team?» { return Team?.name ?? \"\" }",
            nothing("Team"),
        ),
        (
            PAGE,
            "record Team { string name }\npage CartPage() requires «Team» { <p>Your cart</p> }",
            nothing("Team"),
        ),
        (
            SERVER,
            "\
record Team { string name }
@provides
function Result<Team, Denial> team() { return Err(Forbidden) }
expose function string name() requires Team { return Team.name }",
            vec![],
        ),
        // Laros gives this one itself.
        (
            PAGE,
            "page CartPage() uses Location { <p>@{Location.path}</p> }",
            vec![],
        ),
    ]);
}
