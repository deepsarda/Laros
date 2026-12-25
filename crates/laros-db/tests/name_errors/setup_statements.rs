//! A setup statement is "a call into a package, or the setting of a field of a package's object,
//! at a file's top level" (Language specification → Declarations → The order of parts). "The
//! grammar takes both: the names decide" what a statement there is.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{F002, F040, F041},
};

use crate::{Expected, assert_errors, assert_no_errors, error, unknown};

#[track_caller]
fn assert_errors_in_a_component_file(marked: &str, expected: &[Expected]) {
    assert_errors(
        &[
            ("lib/lib.lr", "function void parse() { }\n"),
            (
                "bindings/fmt.ts",
                "export function fmt(x: string): string { return x }\n",
            ),
            ("lib/chart.component.lr", marked),
        ],
        expected,
    );
}

/// The kinds of file whose top level holds them, by rule 1: "in a component's, a page's, a
/// layout's or a store's file, a client file or a worker file".
#[test]
fn a_component_page_layout_store_client_and_worker_file_take_setup_statements() {
    let setup = concat!(
        "import { Chart, Bars } from \"chart.js\"\n",
        "import * as d3 from \"d3\"\n",
        "import Maps from \"maps\"\n",
        "Chart.register(Bars)\n",
        "Chart.defaults.font.size = 12\n",
        "d3.setup()\n",
        "Maps.key = \"a\"\n",
    );
    for (path, rest) in [
        ("lib/a.component.lr", "component A() { <p>a</p> }\n"),
        ("routes/page.lr", "page P() { <p>a</p> }\n"),
        (
            "routes/layout.lr",
            "layout L(Markup children) { <main>@{children}</main> }\n",
        ),
        ("lib/a.store.lr", "store S { mut number n = 0 }\n"),
        ("lib/a.client.lr", "export function void f() { }\n"),
        ("lib/a.worker.lr", "export function void f() { }\n"),
    ] {
        assert_no_errors(&[(path, &format!("{setup}{rest}"))]);
    }
}

/// "error: a server file takes no setup statements. … Write it in the function that needs it.",
/// at the whole statement. `tokens.lr` and `app.config.lr` hold one block, and what else stands there
/// has another error (`config_errors`).
#[test]
fn every_other_kind_of_file_takes_none() {
    for (path, kind) in [
        ("lib/a.server.lr", Arg::from(NoteId::ServerFile)),
        ("routes/api/route.server.lr", Arg::from(NoteId::ServerFile)),
        ("db/todos.lr", Arg::from(NoteId::DatabaseFile)),
        ("lib/a.lr", Arg::from(NoteId::OrdinaryFile)),
        ("lib/a.content.lr", Arg::from(NoteId::ContentFile)),
        ("lib/a.test.lr", Arg::from(NoteId::TestFile)),
    ] {
        let refused = error(F041 { file: kind });
        assert_errors(
            &[(
                path,
                concat!(
                    "import { Chart } from \"chart.js\"\n",
                    "«Chart.register(1)»\n",
                    "«Chart.defaults.font.size = 12»\n",
                ),
            )],
            &[refused.clone(), refused],
        );
    }
}

/// "error: a file's top level runs only setup statements, and refresh is your own function, not
/// a package's. … Call it inside the function or the component that needs it."
#[test]
fn a_statement_that_starts_with_a_name_of_the_file_is_refused_at_the_name() {
    assert_errors_in_a_component_file(
        concat!(
            "«refresh»()\n",
            "«total».x = 1\n",
            "«Card»()\n",
            "«Circle»(1)\n",
            "«Shape».x = 1\n",
            "function void refresh() { }\n",
            "number total = 1\n",
            "union Shape = Circle(number r) | Dot\n",
            "component Card() { <p>a</p> }\n",
        ),
        &[
            error(F040 {
                call: "refresh",
                whose: NoteId::YourOwnFunction,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "total",
                whose: NoteId::YourOwnConstant,
                fix: Arg::from(NoteId::SetItInside),
            }),
            error(F040 {
                call: "Card",
                whose: NoteId::YourOwnDeclaration,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "Circle",
                whose: NoteId::YourOwnCase,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "Shape",
                whose: NoteId::YourOwnType,
                fix: NoteId::RemoveLine,
            }),
        ],
    );
}

#[test]
fn a_statement_that_starts_with_another_name_that_is_no_packages_is_refused_at_the_name() {
    assert_errors_in_a_component_file(
        concat!(
            "import * as lib from \"./lib\"\n",
            "import { fmt } from \"~/bindings/fmt.ts\"\n",
            "import { parse } from \"./lib\"\n",
            "«lib».parse()\n",
            "«parse»()\n",
            "«fmt»(\"x\")\n",
            "«log».info(\"x\")\n",
            "«math».pi = 1\n",
        ),
        &[
            error(F040 {
                call: "lib",
                whose: NoteId::YourOwnModule,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "parse",
                whose: NoteId::YourOwnFunction,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "fmt",
                whose: NoteId::BindingFiles,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "log",
                whose: NoteId::StandardLibrarys,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "math",
                whose: NoteId::StandardLibrarys,
                fix: NoteId::RemoveLine,
            }),
        ],
    );
}

/// In a file that takes none, the name is what's wrong first: a statement has one error, whether
/// its name is the file's or nobody's.
#[test]
fn a_statement_whose_name_is_wrong_has_that_error_alone_in_any_file() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "import { Chart } from \"chart.js\"\n",
                "function void refresh() { }\n",
                "«refresh»()\n",
                "«Chrat».register(1)\n",
            ),
        )],
        &[
            error(F040 {
                call: "refresh",
                whose: NoteId::YourOwnFunction,
                fix: Arg::from(NoteId::CallItInside),
            }),
            unknown("Chrat", Some("Chart")),
        ],
    );
}

#[test]
fn a_statement_that_starts_with_an_unknown_name_is_that_names_error() {
    assert_errors_in_a_component_file(
        concat!(
            "import { Chart } from \"chart.js\"\n",
            "«Chrat».register()\n",
            "«charts».register()\n",
        ),
        // A swap is one edit, and `charts` is two away: a third of its six letters.
        &[
            unknown("Chrat", Some("Chart")),
            unknown("charts", Some("Chart")),
        ],
    );
}

/// The import's error is the statement's: nothing says what its name would have been.
#[test]
fn a_statement_on_an_import_that_failed_has_no_error_of_its_own() {
    assert_errors_in_a_component_file(
        "import { Chart } from «\"./nope\"»\nChart.register(1)\n",
        &[error(F002::Unknown {
            found: "./nope",
            file: "lib/nope.lr",
        })],
    );
}

/// "Calls may be chained. … The package is the one whose import the chain starts with", whatever
/// stands between its calls.
#[test]
fn a_chain_of_calls_that_starts_with_a_packages_import_is_a_setup_statement() {
    assert_no_errors(&[(
        "lib/a.component.lr",
        concat!(
            "import { library, plugin, options } from \"library\"\n",
            "import * as d3 from \"d3\"\n",
            "import Maps from \"maps\"\n",
            "library.use(plugin).start(options)\n",
            "library.use(plugin).use(plugin).plugins[0].start()\n",
            "library()(plugin)()\n",
            "d3.select(\"a\").call(d3.zoom()).on(\"b\", null)\n",
            "Maps\n",
            "  .load(\"key\")\n",
            "  <!-- the map is small -->\n",
            "  .zoom(1)\n",
            "component A() { <p>a</p> }\n",
        ),
    )]);
}

/// "Its target must name an import from a package", so the name the chain starts with is the one
/// error, and the calls after it have none.
#[test]
fn a_chain_of_calls_that_starts_with_no_packages_name_is_refused_at_that_name() {
    assert_errors_in_a_component_file(
        concat!(
            "import * as lib from \"./lib\"\n",
            "import { fmt } from \"~/bindings/fmt.ts\"\n",
            "«refresh»().then(1).run()\n",
            "«total»\n",
            "  .add(1)[0]\n",
            "  .save()\n",
            "«Card»()()\n",
            "«lib».parse().run()\n",
            "«fmt»(\"x\").trim()\n",
            "«log».info(\"x\").flush()\n",
            "function void refresh() { }\n",
            "number total = 1\n",
            "component Card() { <p>a</p> }\n",
        ),
        &[
            error(F040 {
                call: "refresh",
                whose: NoteId::YourOwnFunction,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "total",
                whose: NoteId::YourOwnConstant,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "Card",
                whose: NoteId::YourOwnDeclaration,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "lib",
                whose: NoteId::YourOwnModule,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "fmt",
                whose: NoteId::BindingFiles,
                fix: Arg::from(NoteId::CallItInside),
            }),
            error(F040 {
                call: "log",
                whose: NoteId::StandardLibrarys,
                fix: Arg::from(NoteId::CallItInside),
            }),
        ],
    );
    assert_errors(
        &[(
            "lib/cart.store.lr",
            "«Cart»\n  .add(1)\n  .save()\nstore Cart { mut number n = 0 }\n",
        )],
        &[error(F040 {
            call: "Cart",
            whose: NoteId::YourOwnStore,
            fix: Arg::from(NoteId::CallItInside),
        })],
    );
}

#[test]
fn a_chain_of_calls_in_a_file_that_takes_none_is_one_error_over_all_of_it() {
    let refused = error(F041 {
        file: NoteId::ServerFile,
    });
    assert_errors(
        &[(
            "lib/a.server.lr",
            concat!(
                "import { library, plugin, options } from \"library\"\n",
                "function void refresh() { }\n",
                "«library.use(plugin).start(options)»\n",
                "«library\n",
                "  .use(plugin)\n",
                "  .start(options)»\n",
                "«refresh»().run()\n",
            ),
        )],
        &[
            refused.clone(),
            refused,
            error(F040 {
                call: "refresh",
                whose: NoteId::YourOwnFunction,
                fix: Arg::from(NoteId::CallItInside),
            }),
        ],
    );
}

/// The names in a chain are the first one and those in its calls and indexes: a member's name is
/// the package's to declare.
#[test]
fn an_unknown_name_anywhere_in_a_chain_of_calls_is_its_own_error() {
    assert_errors_in_a_component_file(
        concat!(
            "import { library, plugin } from \"library\"\n",
            "«librray».use(plugin).start()\n",
            "library.use(«plugn»).missing[«nowhere»].start(«absent»)\n",
        ),
        &[
            unknown("librray", Some("library")),
            unknown("plugn", Some("plugin")),
            unknown("nowhere", None),
            unknown("absent", None),
        ],
    );
}
