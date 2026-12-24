//! How far below an initializer the values stand that its calls lead to. "An initializer that calls
//! a function runs it then, so every value the function reads, itself or through the functions it
//! calls, must be declared above that initializer" (Language specification → Declarations →
//! Components, pages and layouts → The body, rule 4). So a value above it that the same code reads
//! hides none below, and functions that call each other in a circle all lead to what any of them
//! reads, "in any order" they stand in.

use laros_hir::{Body, BodyResolution, FileKind};

use super::initializer_call_order::reads_below;
use crate::resolve::{Full, full, resolve_first_item, uses};

#[track_caller]
fn component(src: &str) -> (Body, BodyResolution) {
    println!("{src}");
    resolve_first_item("components/c.component.lr", FileKind::Component, src, false)
}

/// Every order of `parts`.
fn orders<'p>(parts: &[&'p str]) -> Vec<Vec<&'p str>> {
    let Some((&first, rest)) = parts.split_first() else {
        return vec![vec![]];
    };
    let mut all = Vec::new();
    for order in orders(rest) {
        for place in 0..=order.len() {
            let mut with_first = order.clone();
            with_first.insert(place, first);
            all.push(with_first);
        }
    }
    all
}

/// The function reads the value below it first, and one above it after that, or the other way
/// round; and so do two functions it calls.
#[test]
fn a_value_below_is_found_in_either_order_with_one_above() {
    for [first, second] in [["below", "above"], ["above", "below"]] {
        let (body, res) = component(&format!(
            concat!(
                "component C() {{\n",
                "  number above = 1\n",
                "  function number g() {{ return h() }}\n",
                "  number x = g()\n",
                "  number below = 2\n",
                "  function number h() {{ return {} + {} }}\n",
                "  <p>@{{x}}</p>\n",
                "}}\n",
            ),
            first, second
        ));
        assert_eq!(
            full(&res),
            [reads_below(
                uses(&body, "g")[0],
                "x",
                "g, which calls h",
                "below"
            )]
        );

        let (body, res) = component(&format!(
            concat!(
                "component C() {{\n",
                "  number above = 1\n",
                "  function number g() {{ return {}Of() + {}Of() }}\n",
                "  number x = g()\n",
                "  number below = 2\n",
                "  function number aboveOf() {{ return above }}\n",
                "  function number belowOf() {{ return below }}\n",
                "  <p>@{{x}}</p>\n",
                "}}\n",
            ),
            first, second
        ));
        assert_eq!(
            full(&res),
            [reads_below(
                uses(&body, "g")[0],
                "x",
                "g, which calls belowOf",
                "below"
            )]
        );
    }
}

/// Each initializer is measured from its own place: the last, below both values, has no error.
#[test]
fn each_initializer_has_an_error_for_each_value_below_itself() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  function number f() { return g() }\n",
        "  number one = f()\n",
        "  number a = 1\n",
        "  number two = f()\n",
        "  number b = 2\n",
        "  number three = f()\n",
        "  function number g() { return a + b }\n",
        "  <p>@{one} @{two} @{three}</p>\n",
        "}\n",
    ));
    let f = uses(&body, "f");
    let chain = "f, which calls g";
    assert_eq!(
        full(&res),
        [
            reads_below(f[0], "one", chain, "a"),
            reads_below(f[0], "one", chain, "b"),
            reads_below(f[1], "two", chain, "b"),
        ]
    );
}

/// Asserts the errors of the initializers `x`, `y` and so on, each a call of one of `called`,
/// below the functions `above` in each order: each leads to `late`, below it, through its chain,
/// or has no error with none. The function `below`, under `late`, is the one that reads it.
#[track_caller]
fn assert_chains(above: &[&str], below: &str, called: &[(&str, Option<&str>)]) {
    let values = ["w", "x", "y", "z"];
    let initializers: String = values
        .iter()
        .zip(called)
        .map(|(value, (function, _))| format!("  number {value} = {function}()\n"))
        .collect();
    for order in orders(above) {
        let (body, res) = component(&format!(
            "component C(boolean flag) {{\n{}{initializers}  number late = 10\n{below}  <p />\n}}\n",
            order.concat(),
        ));
        let expected: Vec<Full> = values
            .iter()
            .zip(called)
            .filter_map(|(value, (function, chain))| {
                // The initializer's is the last of the calls: the others are in the functions.
                let calls = uses(&body, function);
                let call = *calls.last().expect("a call");
                chain.map(|chain| reads_below(call, value, chain, "late"))
            })
            .collect();
        assert_eq!(full(&res), expected);
    }
}

/// `f` and `g` call each other, and only `f` calls `h`, which reads the value.
#[test]
fn a_function_in_a_circle_of_two_leads_to_what_the_other_one_calls() {
    assert_chains(
        &[
            "  function number f() { return g() + h() }\n",
            "  function number g() { return if (flag) { f() } else { 1 } }\n",
        ],
        "  function number h() { return late }\n",
        &[
            ("f", Some("f, which calls h")),
            ("g", Some("g, which calls f, which calls h")),
        ],
    );
}

/// `a` calls `b` or `d`, `b` calls `c`, and `c` calls `a`: `d` reads the value.
#[test]
fn every_function_in_a_circle_of_three_leads_to_what_one_of_them_calls() {
    assert_chains(
        &[
            "  function number a() { return if (flag) { b() } else { d() } }\n",
            "  function number b() { return c() }\n",
            "  function number c() { return a() }\n",
        ],
        "  function number d() { return late }\n",
        &[
            ("a", Some("a, which calls d")),
            ("b", Some("b, which calls c, which calls a, which calls d")),
            ("c", Some("c, which calls a, which calls d")),
        ],
    );
}

/// The circle of `a` and `b` calls into that of `c` and `d`, and not the other way: what `e`
/// reads for `a` is nothing `c` or `d` leads to.
#[test]
fn a_circle_leads_to_nothing_that_only_the_circle_calling_it_reads() {
    assert_chains(
        &[
            "  function number a() { return if (flag) { b() } else { e() } }\n",
            "  function number b() { return if (flag) { a() } else { c() } }\n",
            "  function number c() { return if (flag) { d() } else { 1 } }\n",
            "  function number d() { return c() }\n",
        ],
        "  function number e() { return late }\n",
        &[
            ("a", Some("a, which calls e")),
            ("b", Some("b, which calls a, which calls e")),
            ("c", None),
            ("d", None),
        ],
    );
}

/// The other way round, the value is read in the circle that's called.
#[test]
fn a_circle_leads_to_what_the_circle_it_calls_reads() {
    assert_chains(
        &[
            "  function number a() { return if (flag) { b() } else { 1 } }\n",
            "  function number b() { return if (flag) { a() } else { c() } }\n",
            "  function number c() { return if (flag) { d() } else { 1 } }\n",
            "  function number d() { return if (flag) { c() } else { e() } }\n",
        ],
        "  function number e() { return late }\n",
        &[
            (
                "a",
                Some("a, which calls b, which calls c, which calls d, which calls e"),
            ),
            ("b", Some("b, which calls c, which calls d, which calls e")),
            ("c", Some("c, which calls d, which calls e")),
            ("d", Some("d, which calls e")),
        ],
    );
}
