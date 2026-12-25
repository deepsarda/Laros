//! An initializer that calls a function of its body runs it then, so every value the function
//! reads, itself or through the functions it calls, must be declared above the initializer
//! (Declarations → Components, pages and layouts → The body, rule 4; Compiler → 10. The front
//! end → Name resolution → Scopes inside a body, rule 5). Code that runs later never starts or extends a chain.

use laros_diagnostics::Code;
use laros_hir::{Body, BodyResolution, ExprId, FileKind, ResolveAnchor};

use crate::resolve::{Full, full, local, resolve_first_item, uses};
use crate::{RelatedLocal, RelatedLocalKind};

fn resolve(file: &str, kind: FileKind, src: &str) -> (Body, BodyResolution) {
    resolve_first_item(file, kind, src, false)
}

fn component(src: &str) -> (Body, BodyResolution) {
    resolve("components/c.component.lr", FileKind::Component, src)
}

/// The error for `value`'s initializer reaching `later` through `chain`, at the initializer's
/// use of the chain's first function.
///
/// Its words are Components, pages and layouts → The body, rule 4's: "`total` is set by
/// calling sum, which calls rate, which reads `taxRate`, declared below (cart.component.lr:9).
/// Move `taxRate` above `total`." The place at its end is the message's own; it prints no
/// other.
pub(super) fn reads_below(at: ExprId, value: &str, chain: &str, later: &str) -> Full {
    (
        Code::F010,
        ResolveAnchor::Expr(at),
        format!("`{value}` is set by calling {chain}, which reads `{later}`, declared below"),
        format!("Move `{later}` above `{value}`."),
        None,
    )
}

#[test]
fn each_initializer_calling_through_to_a_later_value_is_one_error_at_its_call() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  function number f() { return g() }\n",
        "  number a = f()\n",
        "  string b = \"val=@{f()}\"\n",
        "  number later = 42\n",
        "  function number g() { return later }\n",
        "  <p>@{a} @{b}</p>\n",
        "}\n",
    ));
    let f = uses(&body, "f");
    assert_eq!(
        full(&res),
        [
            reads_below(f[0], "a", "f, which calls g", "later"),
            reads_below(f[1], "b", "f, which calls g", "later"),
        ]
    );
}

#[test]
fn a_function_reading_a_value_declared_below_it_is_the_not_declared_yet_error_only() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  function number readDirect() { return later }\n",
        "  number a = readDirect()\n",
        "  number later = 42\n",
        "  <p>@{a}</p>\n",
        "}\n",
    ));
    assert_eq!(
        full(&res),
        [(
            Code::F006,
            ResolveAnchor::Expr(uses(&body, "later")[0]),
            format!(
                "`later` isn't declared yet: it's declared below, at [C block local {}]",
                local(&body, "later").into_raw()
            ),
            String::from("Move its declaration above this line."),
            Some(RelatedLocal {
                local: local(&body, "later"),
                kind: RelatedLocalKind::DeclaredBelow,
            }),
        )]
    );
}

#[test]
fn calling_through_to_values_declared_above_is_fine() {
    let (_, res) = component(concat!(
        "component C() {\n",
        "  number base = 10\n",
        "  function number f() { return g() }\n",
        "  number total = f()\n",
        "  function number g() { return base + 5 }\n",
        "  <p>@{total}</p>\n",
        "}\n",
    ));
    assert_eq!(full(&res), []);
}

#[test]
fn an_initializer_reaching_its_own_value_reads_it_before_it_has_one() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  function number getX() { return readX() }\n",
        "  number x = getX()\n",
        "  function number readX() { return x }\n",
        "  <p>@{x}</p>\n",
        "}\n",
    ));
    assert_eq!(
        full(&res),
        [(
            Code::F013,
            ResolveAnchor::Expr(uses(&body, "getX")[0]),
            String::from(
                "`x` is set by calling getX, which calls readX, which reads `x` itself, before it has a value"
            ),
            String::from("Set `x` without calling a function that reads `x`."),
            None,
        )]
    );
}

#[test]
fn mutually_recursive_functions_are_walked_once_and_the_later_read_is_reported() {
    let (body, res) = component(concat!(
        "component C(boolean flag) {\n",
        "  function number f() { return g() }\n",
        "  number x = f()\n",
        "  number later = 10\n",
        "  function number g() { return if (flag) { f() } else { later } }\n",
        "  <p>@{x}</p>\n",
        "}\n",
    ));
    assert_eq!(
        full(&res),
        [reads_below(
            uses(&body, "f")[0],
            "x",
            "f, which calls g",
            "later"
        )]
    );
}

#[test]
fn the_shortest_call_chain_is_named() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  function number viaTwo() { return step() }\n",
        "  function number viaOne() { return readLater() }\n",
        "  number a = viaTwo() + viaOne()\n",
        "  number later = 1\n",
        "  function number step() { return readLater() }\n",
        "  function number readLater() { return later }\n",
        "}\n",
    ));
    assert_eq!(
        full(&res),
        [reads_below(
            uses(&body, "viaOne")[0],
            "a",
            "viaOne, which calls readLater",
            "later"
        )]
    );
}

#[test]
fn of_two_equally_short_chains_the_one_the_initializer_calls_first_is_named() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  function number first() { return readLater() }\n",
        "  function number second() { return readLater() }\n",
        "  number a = second() + first()\n",
        "  number later = 1\n",
        "  function number readLater() { return later }\n",
        "}\n",
    ));
    assert_eq!(
        full(&res),
        [reads_below(
            uses(&body, "second")[0],
            "a",
            "second, which calls readLater",
            "later"
        )]
    );
}

#[test]
fn each_later_value_reached_is_its_own_error() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  function number f() { return g() }\n",
        "  number a = f()\n",
        "  number one = 1\n",
        "  number two = 2\n",
        "  function number g() { return one + two }\n",
        "}\n",
    ));
    let f = uses(&body, "f")[0];
    assert_eq!(
        full(&res),
        [
            reads_below(f, "a", "f, which calls g", "one"),
            reads_below(f, "a", "f, which calls g", "two"),
        ]
    );
}

/// Reading it twice, by two functions or by one, is one mistake: moving the value up mends both.
#[test]
fn a_later_value_read_twice_on_the_way_is_one_error() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  function number f() { return g() + h() + g() }\n",
        "  number a = f() + f()\n",
        "  number later = 1\n",
        "  function number g() { return later + later }\n",
        "  function number h() { return later }\n",
        "}\n",
    ));
    assert_eq!(
        full(&res),
        [reads_below(
            uses(&body, "f")[0],
            "a",
            "f, which calls g",
            "later"
        )]
    );
}

#[test]
fn a_nested_function_called_where_it_stands_is_a_step_of_the_chain() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  function number outer() {\n",
        "    function number inner() { return readLater() }\n",
        "    return inner()\n",
        "  }\n",
        "  number a = outer()\n",
        "  number later = 1\n",
        "  function number readLater() { return later }\n",
        "}\n",
    ));
    assert_eq!(
        full(&res),
        [reads_below(
            uses(&body, "outer")[0],
            "a",
            "outer, which calls inner, which calls readLater",
            "later"
        )]
    );
}

#[test]
fn calls_in_branches_loops_and_markup_of_an_initializer_are_one_error_per_initializer() {
    let (body, res) = component(concat!(
        "component C(boolean c, List<number> xs) {\n",
        "  function number getLater() { return readLater() }\n",
        "  number a = if (c) {\n",
        "    mut number s = 0\n",
        "    if (c) {\n",
        "      s = 1\n",
        "    } else if (!c) {\n",
        "      s = getLater()\n",
        "    }\n",
        "    for (number item of xs) {\n",
        "      s = getLater()\n",
        "    }\n",
        "    while (c) {\n",
        "      s = getLater()\n",
        "    }\n",
        "    s\n",
        "  } else {\n",
        "    0\n",
        "  }\n",
        "  Markup m = <div>\n",
        "    @if (c) {\n",
        "      <span>@{getLater()}</span>\n",
        "    }\n",
        "  </div>\n",
        "  number later = 7\n",
        "  function number readLater() { return later }\n",
        "  <p>@{a} @{m}</p>\n",
        "}\n",
    ));
    let calls = uses(&body, "getLater");
    assert_eq!(calls.len(), 4);
    let chain = "getLater, which calls readLater";
    assert_eq!(
        full(&res),
        [
            reads_below(calls[0], "a", chain, "later"),
            reads_below(calls[3], "m", chain, "later"),
        ]
    );
}

#[test]
fn a_lambda_handed_straight_to_a_call_runs_then() {
    let (body, res) = component(concat!(
        "component C(List<number> xs) {\n",
        "  function number f() { return g() }\n",
        "  List<number> doubled = xs.map((number n) => f())\n",
        "  number later = 1\n",
        "  function number g() { return later }\n",
        "}\n",
    ));
    assert_eq!(
        full(&res),
        [reads_below(
            uses(&body, "f")[0],
            "doubled",
            "f, which calls g",
            "later"
        )]
    );
}

#[test]
fn a_called_function_handing_a_lambda_straight_to_a_call_runs_it_then() {
    let (body, res) = component(concat!(
        "component C(List<number> xs) {\n",
        "  function List<number> mapAll() { return xs.map((number n) => readLater()) }\n",
        "  List<number> doubled = mapAll()\n",
        "  number later = 1\n",
        "  function number readLater() { return later }\n",
        "}\n",
    ));
    assert_eq!(
        full(&res),
        [reads_below(
            uses(&body, "mapAll")[0],
            "doubled",
            "mapAll, which calls readLater",
            "later"
        )]
    );
}

/// Code that runs later never starts a chain and never carries one: each of these reads
/// `later` through `f` and `g` only after every value is set.
macro_rules! runs_later {
    ($($name:ident: $file:literal, $kind:ident, $src:expr;)*) => {$(
        #[test]
        fn $name() {
            let (_, res) = resolve($file, FileKind::$kind, $src);
            assert_eq!(full(&res), [], "got: {}", res.dump());
        }
    )*};
}

runs_later! {
    a_kept_lambda_runs_later:
        "components/c.component.lr", Component, concat!(
            "component C() {\n",
            "  function number f() { return g() }\n",
            "  (() => number) fn = () => f()\n",
            "  number later = 1\n",
            "  function number g() { return later }\n",
            "}\n",
        );
    an_event_handler_runs_later:
        "components/c.component.lr", Component, concat!(
            "component C() {\n",
            "  function number f() { return g() }\n",
            "  Markup m = <button on:click=@{() => f()}>Go</button>\n",
            "  number later = 1\n",
            "  function number g() { return later }\n",
            "}\n",
        );
    an_effect_runs_later:
        "components/c.component.lr", Component, concat!(
            "component C() {\n",
            "  function number f() { return g() }\n",
            "  effect { f() }\n",
            "  number later = 1\n",
            "  function number g() { return later }\n",
            "}\n",
        );
    a_mount_runs_later:
        "components/c.component.lr", Component, concat!(
            "component C() {\n",
            "  function number f() { return g() }\n",
            "  mount number c = f()\n",
            "  number later = 1\n",
            "  function number g() { return later }\n",
            "}\n",
        );
    a_timer_in_a_called_function_runs_later:
        "components/c.component.lr", Component, concat!(
            "component C() {\n",
            "  function number schedule() {\n",
            "    after(1s) { readLater() }\n",
            "    return 1\n",
            "  }\n",
            "  number a = schedule()\n",
            "  number later = 1\n",
            "  function number readLater() { return later }\n",
            "}\n",
        );
    an_after_response_block_in_a_called_function_runs_later:
        "components/c.component.lr", Component, concat!(
            "component C() {\n",
            "  function number send() {\n",
            "    after response { readLater() }\n",
            "    return 1\n",
            "  }\n",
            "  number a = send()\n",
            "  number later = 1\n",
            "  function number readLater() { return later }\n",
            "}\n",
        );
    a_function_nested_in_a_called_function_runs_only_when_called:
        "components/c.component.lr", Component, concat!(
            "component C() {\n",
            "  function number outer() {\n",
            "    function number inner() { return readLater() }\n",
            "    return 2\n",
            "  }\n",
            "  number a = outer()\n",
            "  number later = 1\n",
            "  function number readLater() { return later }\n",
            "}\n",
        );
    a_lambda_a_called_function_returns_runs_later:
        "components/c.component.lr", Component, concat!(
            "component C() {\n",
            "  function (() => number) makeReader() { return () => readLater() }\n",
            "  (() => number) reader = makeReader()\n",
            "  number later = 1\n",
            "  function number readLater() { return later }\n",
            "}\n",
        );
    an_action_task_lambda_runs_on_submit:
        "components/c.component.lr", Component, concat!(
            "component C() {\n",
            "  function number f() { return g() }\n",
            "  Action<void, number> run = action(() => f())\n",
            "  number later = 1\n",
            "  function number g() { return later }\n",
            "}\n",
        );
    a_form_task_lambda_runs_on_submit:
        "components/c.component.lr", Component, concat!(
            "component C() {\n",
            "  function number f() { return g() }\n",
            "  Form<number, number> form = formFor((number n) => f())\n",
            "  number later = 1\n",
            "  function number g() { return later }\n",
            "}\n",
        );
    markup_and_a_root_if_are_evaluated_after_every_value:
        "components/c.component.lr", Component, concat!(
            "component C(boolean c) {\n",
            "  function number f() { return g() }\n",
            "  <p>@{f()}</p>\n",
            "  if (c) { <p>@{f()}</p> }\n",
            "  number later = 1\n",
            "  function number g() { return later }\n",
            "}\n",
        );
    a_head_may_read_values_declared_below:
        "routes/p/page.lr", Page, concat!(
            "page P() {\n",
            "  head { title: \"@{f()}\" }\n",
            "  function string f() { return g() }\n",
            "  string later = \"x\"\n",
            "  function string g() { return later }\n",
            "}\n",
        );
}

#[test]
fn an_initializer_calling_a_function_declared_below_it_is_not_declared_yet() {
    let (body, res) = component(
        "component Foo() {\n  number a = helper()\n  number b = 1\n  function number helper() { return b }\n}\n",
    );
    assert_eq!(
        full(&res),
        [(
            Code::F006,
            ResolveAnchor::Expr(uses(&body, "helper")[0]),
            format!(
                "`helper` isn't declared yet: it's declared below, at [Foo block local {}]",
                local(&body, "helper").into_raw()
            ),
            String::from("Move its declaration above this line."),
            Some(RelatedLocal {
                local: local(&body, "helper"),
                kind: RelatedLocalKind::DeclaredBelow,
            }),
        )]
    );
}
