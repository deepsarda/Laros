//! A constant "declared in the same body, that's set directly to a lambda or to a function's name"
//! is checked as that function is (Language specification → Effects and contexts → Functions as
//! values, rule 1). So an initializer that calls one runs the function then, and every value it
//! reads must be declared above (Declarations → Components, pages and layouts → The body, rule 4).

use laros_diagnostics::Code;
use laros_hir::{Body, BodyResolution, FileKind, ResolveAnchor};

use crate::resolve::initializer_call_order::reads_below;
use crate::resolve::{Full, full, resolve_first_item, uses};

const COMPONENT: (&str, FileKind) = ("components/c.component.lr", FileKind::Component);

fn resolve((path, kind): (&str, FileKind), src: &str) -> (Body, BodyResolution) {
    resolve_first_item(path, kind, src, false)
}

/// A component with `above` in its body, then `taxRate`, and `withTax`, which reads it.
fn component(above: &str) -> (Body, BodyResolution) {
    let src = format!(
        "component Cart(List<number> xs, () => number given) {{\n\
         \x20 function number total() {{ return withTax(10) }}\n\
         {above}\
         \x20 mut number taxRate = 2\n\
         \x20 function number withTax(number n) {{ return n * taxRate }}\n\
         }}\n"
    );
    println!("{src}");
    resolve(COMPONENT, &src)
}

/// The error of `shown`, whose initializer uses `called` first there, by the chain `chain`.
fn reads_the_rate(body: &Body, called: &str, value: &str, chain: &str) -> Full {
    let at = *uses(body, called).last().expect("a use");
    reads_below(at, value, chain, "taxRate")
}

/// "`total` is set by calling sum, which calls rate, which reads `taxRate`, declared below": every
/// step is named, the constant too.
#[test]
fn a_called_constant_is_a_step_of_the_chain_before_the_function_it_holds() {
    let through_total = "compute, which calls total, which calls withTax";
    for (constant, chain) in [
        ("() => number compute = total", through_total),
        ("() => number compute = () => total()", through_total),
        (
            "() => number compute = () => { return total() }",
            through_total,
        ),
        (
            "() => number first = total\n  () => number compute = first",
            "compute, which calls first, which calls total, which calls withTax",
        ),
    ] {
        let (body, res) = component(&format!("  {constant}\n  number shown = compute()\n"));
        assert_eq!(
            full(&res),
            [reads_the_rate(&body, "compute", "shown", chain)]
        );
    }
}

/// Its lambda reads one of them, and the function that calls it reads the constant.
#[test]
fn a_constant_declared_below_the_initializer_is_an_error_beside_the_value_it_reads() {
    let (body, res) = resolve(
        COMPONENT,
        concat!(
            "component Cart() {\n",
            "  function number early() { return late() }\n",
            "  number shown = early()\n",
            "  number base = 1\n",
            "  () => number compute = () => base\n",
            "  function number late() { return compute() }\n",
            "}\n",
        ),
    );
    let at = uses(&body, "early")[0];
    assert_eq!(
        full(&res),
        [
            // The constant is a value too, so it must be set before it's called.
            reads_below(at, "shown", "early, which calls late", "compute"),
            reads_below(
                at,
                "shown",
                "early, which calls late, which calls compute",
                "base"
            ),
        ]
    );
}

/// "A function handed straight to the code that calls it is checked there."
#[test]
fn a_constant_handed_straight_to_a_call_runs_there() {
    let chain = "compute, which calls total, which calls withTax";
    let (body, res) = component(concat!(
        "  function number run(() => number f) { return f() }\n",
        "  () => number compute = total\n",
        "  number shown = run(compute)\n",
    ));
    assert_eq!(
        full(&res),
        [reads_the_rate(&body, "compute", "shown", chain)]
    );
    let (body, res) = component(concat!(
        "  (number) => number compute = (number x) => total()\n",
        "  List<number> shown = xs.map(compute)\n",
    ));
    assert_eq!(
        full(&res),
        [reads_the_rate(&body, "compute", "shown", chain)]
    );
}

#[test]
fn a_constant_that_a_called_function_or_an_initializers_block_calls_is_a_step_too() {
    let (body, res) = component(concat!(
        "  function number whole() {\n",
        "    () => number compute = () => withTax(1)\n",
        "    () => number again = compute\n",
        "    return again()\n",
        "  }\n",
        "  number shown = whole()\n",
    ));
    let chain = "whole, which calls again, which calls compute, which calls withTax";
    assert_eq!(full(&res), [reads_the_rate(&body, "whole", "shown", chain)]);

    let (body, res) = component(concat!(
        "  () => number compute = total\n",
        "  function number whole() { return compute() }\n",
        "  number shown = whole()\n",
    ));
    let chain = "whole, which calls compute, which calls total, which calls withTax";
    assert_eq!(full(&res), [reads_the_rate(&body, "whole", "shown", chain)]);

    let (body, res) = component(concat!(
        "  number shown = if (xs.length == 0) {\n",
        "    () => number compute = total\n",
        "    compute()\n",
        "  } else { 1 }\n",
    ));
    let chain = "compute, which calls total, which calls withTax";
    assert_eq!(
        full(&res),
        [reads_the_rate(&body, "compute", "shown", chain)]
    );
}

#[test]
fn an_initializer_that_calls_a_constant_which_reads_it_reads_itself() {
    let (body, res) = resolve(
        COMPONENT,
        concat!(
            "component Cart() {\n",
            "  function number total() { return withTax(10) }\n",
            "  () => number compute = total\n",
            "  number shown = compute()\n",
            "  function number withTax(number n) { return n * shown }\n",
            "}\n",
        ),
    );
    assert_eq!(
        full(&res),
        [(
            Code::F013,
            ResolveAnchor::Expr(uses(&body, "compute")[0]),
            String::from(
                "`shown` is set by calling compute, which calls total, which calls withTax, \
                 which reads `shown` itself, before it has a value"
            ),
            String::from("Set `shown` without calling a function that reads `shown`."),
            None,
        )]
    );
}

#[test]
fn a_page_a_layout_and_a_store_are_checked_the_same_way() {
    let chain = "compute, which calls total, which calls rate";
    for (file, head) in [
        (("routes/page.lr", FileKind::Page), "page P()"),
        (
            ("routes/layout.lr", FileKind::Layout),
            "layout L(Markup children)",
        ),
        (("lib/a.store.lr", FileKind::Store), "store S"),
    ] {
        println!("{head}");
        let (body, res) = resolve(
            file,
            &format!(
                "{head} {{\n  function number total() {{ return rate() }}\n  \
                 () => number compute = total\n  derived number shown = compute()\n  \
                 mut number taxRate = 2\n  function number rate() {{ return taxRate }}\n}}\n"
            ),
        );
        assert_eq!(
            full(&res),
            [reads_the_rate(&body, "compute", "shown", chain)]
        );
    }
}

/// Nothing here calls a constant while a value is set. A `mut` can hold another function by then,
/// and a parameter's is the caller's.
#[test]
fn a_constant_that_is_only_kept_and_a_mut_or_a_parameter_that_is_called_are_fine() {
    for above in [
        "  () => number compute = total\n",
        "  () => number compute = total\n  List<() => number> all = [compute, total]\n",
        "  () => number compute = total\n  () => number wrapped = () => compute()\n",
        "  () => number compute = total\n  Action<void, number> a = action(() => compute())\n",
        "  () => number compute = total\n  Markup m = <button on:click=@{() => compute()}>a</button>\n",
        "  () => number compute = total\n  effect { compute() }\n",
        "  () => number compute = total\n  <p>@{compute()}</p>\n",
        "  mut () => number compute = total\n  number shown = compute()\n",
        "  () => number compute = given\n  number shown = compute()\n",
        "  function number quiet() {\n    () => number compute = total\n    return 1\n  }\n  number shown = quiet()\n",
    ] {
        let (_, res) = component(above);
        assert_eq!(full(&res), [], "{}", res.dump());
    }
}

#[test]
fn a_constant_that_reaches_only_values_above_its_call_is_fine() {
    let (_, res) = resolve(
        COMPONENT,
        concat!(
            "component Cart() {\n",
            "  mut number taxRate = 2\n",
            "  function number total() { return withTax(10) }\n",
            "  () => number compute = total\n",
            "  () => number rate = () => taxRate\n",
            "  number shown = compute() + rate()\n",
            "  mut number below = 1\n",
            "  function number withTax(number n) { return n * taxRate }\n",
            "  <p>@{shown} @{below}</p>\n",
            "}\n",
        ),
    );
    assert_eq!(full(&res), [], "{}", res.dump());
    let (_, res) = resolve(
        ("routes/page.lr", FileKind::Page),
        concat!(
            "page P() {\n",
            "  head { title: compute() }\n",
            "  function string total() { return label() }\n",
            "  () => string compute = total\n",
            "  string name = \"a\"\n",
            "  function string label() { return name }\n",
            "}\n",
        ),
    );
    assert_eq!(full(&res), [], "{}", res.dump());
}
