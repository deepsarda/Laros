//! A constant "declared in the same body, that's set directly to a lambda or to a function's name"
//! is checked as that function is (Language specification → Effects and contexts → Functions as
//! values, rule 1). So an initializer that calls one runs the function then, and every value it
//! reads must be declared above (Declarations → Components, pages and layouts → The body, rule 4).

use laros_diagnostics::messages::F055;
use laros_hir::{Body, BodyResolution, FileKind, ResolveAnchor};

use crate::resolve::initializer_call_order::reads_below;
use crate::resolve::{Full, full, full_at, resolve_first_item, uses};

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

/// The error of `value`, whose initializer uses `called` first there, and that leads to `taxRate`.
fn reads_the_rate(body: &Body, called: &str, value: &str) -> Full {
    let at = *uses(body, called).last().expect("a use");
    reads_below(at, value, called, "taxRate")
}

/// "`total` calls `sum`, and that uses `taxRate`, which only gets its value further below": the name is
/// what the initializer calls, the constant.
#[test]
fn a_called_constant_is_a_step_of_the_chain_before_the_function_it_holds() {
    for constant in [
        "() => number compute = total",
        "() => number compute = () => total()",
        "() => number compute = () => { return total() }",
        "() => number first = total\n  () => number compute = first",
    ] {
        let (body, res) = component(&format!("  {constant}\n  number shown = compute()\n"));
        assert_eq!(full(&res), [reads_the_rate(&body, "compute", "shown")]);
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
            reads_below(at, "shown", "early", "compute"),
            reads_below(at, "shown", "early", "base"),
        ]
    );
}

/// "A function handed straight to the code that calls it is checked there."
#[test]
fn a_constant_handed_straight_to_a_call_runs_there() {
    let (body, res) = component(concat!(
        "  function number run(() => number f) { return f() }\n",
        "  () => number compute = total\n",
        "  number shown = run(compute)\n",
    ));
    assert_eq!(full(&res), [reads_the_rate(&body, "compute", "shown")]);
    let (body, res) = component(concat!(
        "  (number) => number compute = (number x) => total()\n",
        "  List<number> shown = xs.map(compute)\n",
    ));
    assert_eq!(full(&res), [reads_the_rate(&body, "compute", "shown")]);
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
    assert_eq!(full(&res), [reads_the_rate(&body, "whole", "shown")]);

    let (body, res) = component(concat!(
        "  () => number compute = total\n",
        "  function number whole() { return compute() }\n",
        "  number shown = whole()\n",
    ));
    assert_eq!(full(&res), [reads_the_rate(&body, "whole", "shown")]);

    let (body, res) = component(concat!(
        "  number shown = if (xs.length == 0) {\n",
        "    () => number compute = total\n",
        "    compute()\n",
        "  } else { 1 }\n",
    ));
    assert_eq!(full(&res), [reads_the_rate(&body, "compute", "shown")]);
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
        [full_at(
            ResolveAnchor::Expr(uses(&body, "compute")[0]),
            F055::ThroughAFunction {
                name: "shown",
                function: "compute"
            },
            None
        )]
    );
}

#[test]
fn a_page_a_layout_and_a_store_are_checked_the_same_way() {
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
        assert_eq!(full(&res), [reads_the_rate(&body, "compute", "shown")]);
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
