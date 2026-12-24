//! The kind of every body, for each kind of declaration it can stand in: "every body is one of
//! three kinds, and where it's written decides which" (Language specification → Expressions →
//! Calls, rule 6, its table). A lambda "has the kind of the body it's written in, unless it's a
//! task itself, or a handler: a lambda given to `on:`, a timer or `onDone:` has a lifetime wherever
//! it's written".

use laros_hir::{BodyKind, FileKind, ItemKind};

use super::tasks_named_by_their_function::{kinds, kinds_of};
use crate::resolve::{full, resolve_first_item};
use BodyKind::{Lifetime, Test, WaitedCalls};

/// One of each body there can be inside another, and each with a lambda in it. The last one
/// stands behind them all, in the declaration's own body again.
const INNER: &str = concat!(
    "  function number own(number n) { return [n].map((number inOwn) => inOwn).length }\n",
    "  List<number> plain = [1].map((number inPlain) => own(inPlain))\n",
    "  Action<number, void, string> made = action(\n",
    "    (number task) => {\n",
    "      function number inTask() { return 1 }\n",
    "      Markup go = <i on:click=@{(number clickInTask) => log.info(clickInTask)}>a</i>\n",
    "      log.info([task].map((number afterClickInTask) => inTask()), go)\n",
    "    },\n",
    "    onDone: (string done) => log.info([done].map((string inDone) => inDone)),\n",
    "  )\n",
    "  Markup shown = <b on:click=@{(number click) => {\n",
    "    Action<void, void, string> again = action((string taskInClick) => {\n",
    "      log.info([1].map((number inTaskInClick) => inTaskInClick))\n",
    "    })\n",
    "    after(5s) { log.info([1].map((number inTimer) => inTimer)) }\n",
    "    log.info([click].map((number afterTaskInClick) => afterTaskInClick), again)\n",
    "  }}>b</b>\n",
    "  List<number> rest = [1].map((number last) => last)\n",
);

/// What each body of [`INNER`] is in one of kind `around`.
fn inner(around: BodyKind) -> [(&'static str, BodyKind); 15] {
    [
        ("own", around),
        ("(inOwn)", around),
        ("(inPlain)", around),
        ("(task)", WaitedCalls),
        ("inTask", WaitedCalls),
        ("on: (clickInTask)", Lifetime),
        ("(afterClickInTask)", WaitedCalls),
        ("(done)", Lifetime),
        ("(inDone)", Lifetime),
        ("on: (click)", Lifetime),
        ("(taskInClick)", WaitedCalls),
        ("(inTaskInClick)", WaitedCalls),
        ("(inTimer)", Lifetime),
        ("(afterTaskInClick)", Lifetime),
        ("(last)", around),
    ]
}

/// Asserts the kinds in each declaration `head`, of kind `item` in a file of kind `file` at
/// `path`: its own body is of kind `root`, and those in it are as [`inner`] has them.
#[track_caller]
fn assert_kinds_in(root: BodyKind, rows: &[(&str, FileKind, ItemKind, &str)]) {
    for &(path, file, item, head) in rows {
        let src = format!("{head} {{\n{INNER}}}\n");
        println!("{path}:\n{src}");
        let (body, res) = resolve_first_item(path, file, &src, false);
        assert_eq!(full(&res), []);
        assert_eq!(
            kinds_of(item, file, &body, &res),
            kinds(root, &inner(root)),
            "{path}: {head}"
        );
    }
}

/// "Every function of a server file, of `db/` and of a worker file. Every top-level function of any
/// other file but a `.test.lr` file, a component's or a page's file included."
#[test]
fn a_top_level_function_of_any_file_but_a_test_file_waits_for_its_calls() {
    let head = "function void f()";
    assert_kinds_in(
        WaitedCalls,
        &[
            (
                "lib/a.server.lr",
                FileKind::Server,
                ItemKind::Function,
                head,
            ),
            (
                "routes/a/route.server.lr",
                FileKind::RouteServer,
                ItemKind::Function,
                head,
            ),
            ("db/a.lr", FileKind::Database, ItemKind::Function, head),
            (
                "lib/a.worker.lr",
                FileKind::Worker,
                ItemKind::Function,
                head,
            ),
            (
                "lib/a.client.lr",
                FileKind::Client,
                ItemKind::Function,
                head,
            ),
            ("lib/a.lr", FileKind::Ordinary, ItemKind::Function, head),
            (
                "components/a.component.lr",
                FileKind::Component,
                ItemKind::Function,
                head,
            ),
            ("lib/a.store.lr", FileKind::Store, ItemKind::Function, head),
            ("routes/a/page.lr", FileKind::Page, ItemKind::Function, head),
            (
                "routes/a/layout.lr",
                FileKind::Layout,
                ItemKind::Function,
                head,
            ),
        ],
    );
}

/// "The body of a component, page, layout or store", whichever file it stands in.
#[test]
fn a_component_a_page_a_layout_and_a_store_have_a_lifetime() {
    assert_kinds_in(
        Lifetime,
        &[
            (
                "components/a.component.lr",
                FileKind::Component,
                ItemKind::Component,
                "component C()",
            ),
            (
                "lib/a.lr",
                FileKind::Ordinary,
                ItemKind::Component,
                "component C()",
            ),
            (
                "routes/a/page.lr",
                FileKind::Page,
                ItemKind::Page,
                "page P()",
            ),
            (
                "routes/not-found.lr",
                FileKind::NotFound,
                ItemKind::Page,
                "page P()",
            ),
            (
                "routes/a/layout.lr",
                FileKind::Layout,
                ItemKind::Layout,
                "layout L(Markup children)",
            ),
            (
                "lib/a.store.lr",
                FileKind::Store,
                ItemKind::Store,
                "store S",
            ),
        ],
    );
}

/// "Its initializers, its markup, its handlers, its timer blocks, its `effect`, `cleanup` and
/// `mount`."
#[test]
fn a_lambda_in_each_part_of_a_component_has_its_lifetime() {
    let src = concat!(
        "component C(List<number> xs) {\n",
        "  number first = xs.map((number inInitializer) => inInitializer)[0]\n",
        "  mut number count = xs.map((number inState) => inState)[0]\n",
        "  mount List<number> ys = xs.map((number inMount) => inMount) cleanup {\n",
        "    log.info(xs.map((number inMountsCleanup) => inMountsCleanup))\n",
        "  }\n",
        "  effect { log.info(xs.map((number inEffect) => inEffect)) } cleanup {\n",
        "    log.info(xs.map((number inEffectsCleanup) => inEffectsCleanup))\n",
        "  }\n",
        "  every(5s) { log.info(xs.map((number inTimer) => inTimer)) }\n",
        "  function void own() { log.info(xs.map((number inOwn) => inOwn)) }\n",
        "  <p on:click=@{(number click) => { own() }}>\n",
        "    @{first} @{count} @{ys?.length}\n",
        "    @for (number x of xs.map((number inFor) => inFor); key x) { <b>@{x}</b> }\n",
        "    @{xs.map((number inMarkup) => <i>@{inMarkup}</i>)}\n",
        "  </p>\n",
        "}\n",
    );
    let path = "components/a.component.lr";
    let (body, res) = resolve_first_item(path, FileKind::Component, src, false);
    assert_eq!(full(&res), []);
    let written = [
        "(inInitializer)",
        "(inState)",
        "(inMount)",
        "(inMountsCleanup)",
        "(inEffect)",
        "(inEffectsCleanup)",
        "(inTimer)",
        "own",
        "(inOwn)",
        "on: (click)",
        "(inFor)",
        "(inMarkup)",
    ];
    assert_eq!(
        kinds_of(ItemKind::Component, FileKind::Component, &body, &res),
        kinds(Lifetime, &written.map(|written| (written, Lifetime)))
    );
}

/// "The body of a `test`", in a file of its own and beside the code it tests, "and every function of
/// a `.test.lr` file", with the functions and lambdas inside it.
#[test]
fn a_test_and_a_function_of_a_test_file_have_a_tests_body() {
    assert_kinds_in(
        Test,
        &[
            (
                "lib/a.test.lr",
                FileKind::Test,
                ItemKind::Test,
                "test \"a\"",
            ),
            (
                "lib/a.test.lr",
                FileKind::Test,
                ItemKind::Function,
                "function void f()",
            ),
            ("lib/a.lr", FileKind::Ordinary, ItemKind::Test, "test \"a\""),
            (
                "lib/a.server.lr",
                FileKind::Server,
                ItemKind::Test,
                "test \"a\"",
            ),
        ],
    );
}

/// The handler of an element that a plain function gives, and of one in the value of an `if`.
#[test]
fn a_handler_in_the_markup_a_plain_function_returns_has_a_lifetime() {
    let src = concat!(
        "function Markup row(boolean big) {\n",
        "  return <p>\n",
        "    <b on:click=@{(number one) => log.info(one)}>a</b>\n",
        "    @if (big) { <b on:click=@{(number two) => log.info(two)}>b</b> }\n",
        "    @{[1].map((number item) => <b on:click=@{(number three) => log.info(three)}>c</b>)}\n",
        "  </p>\n",
        "}\n",
    );
    let path = "components/a.component.lr";
    let (body, res) = resolve_first_item(path, FileKind::Component, src, false);
    assert_eq!(full(&res), []);
    assert_eq!(
        kinds_of(ItemKind::Function, FileKind::Component, &body, &res),
        kinds(
            WaitedCalls,
            &[
                ("on: (one)", Lifetime),
                ("on: (two)", Lifetime),
                ("(item)", WaitedCalls),
                ("on: (three)", Lifetime),
            ]
        )
    );
}
