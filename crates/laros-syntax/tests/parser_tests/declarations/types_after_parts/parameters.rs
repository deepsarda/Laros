//! A parameter of a function or a lambda.

use crate::around::assert_none;
use crate::{Entry, assert_parse, at};

use super::{PARTS, TYPE_AS_A_PARAMETER, apart, misread, types};

/// Texts with `§` for one of the parameters.
const PLACES: [(Entry, &str); 14] = [
    (
        Entry::File,
        "function number f(§) { return 1 }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function number f(§, number n) { return n }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "expose function number f(\n  number n,\n  §,\n) {\n  return n\n}\nnumber a = 1\n",
    ),
    (
        Entry::File,
        "function void f() {\n  function number g(§) { return 1 }\n  b()\n}\n",
    ),
    (
        Entry::File,
        "store S {\n  function void f(§) { g() }\n  number n = 1\n}\n",
    ),
    (
        Entry::File,
        "impl R {\n  function void f(§) { g() }\n  function void h() { g() }\n}\n",
    ),
    (
        Entry::File,
        "interface I {\n  function void f(§)\n  function void h()\n}\n",
    ),
    (Entry::Body, "b(l.map((§) => 1))\ny = 2\n"),
    (Entry::Body, "b(l.map((§) => ({ a: 1 })))\ny = 2\n"),
    (
        Entry::Body,
        "b(l.map((§, number i) => <p>a</p>), 2)\ny = 2\n",
    ),
    (
        Entry::Body,
        "l.forEach((number i, §) => {\n  g(1)\n  h(2)\n}, [2])\ny = 2\n",
    ),
    (Entry::Body, "x = (§) => 1\ny = 2\n"),
    (
        Entry::Body,
        "for (Todo t of l.filter((§) => true)) { g(t) }\ny = 2\n",
    ),
    (
        Entry::Content,
        "<button on:click=@{(§) => g()}>a</button>\n<p>b</p>\n",
    ),
];

#[test]
fn a_type_after_the_parts_of_a_parameter_is_part_of_the_one_error_over_them() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for place in PLACES {
        for ty in types().chain([TYPE_AS_A_PARAMETER]) {
            for (parts, names) in PARTS {
                let written = format!("{parts}: {ty}");
                wrong.extend(misread(place, &written, "Point p", &names, |start| {
                    apart(start, &written)
                }));
                all += 1;
            }
        }
    }
    assert_none(&wrong, all);
}

/// The `=` after the type is the parameter's, and its value is part of the error too.
#[test]
fn a_default_value_after_the_type_is_part_of_the_one_error() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for place in PLACES {
        let values = ["{}", "{ x: () => 1 }", "a.b"].into_iter().cycle();
        for (ty, value) in types().zip(values) {
            let written = format!("{{ x }}: {ty} = {value}");
            wrong.extend(misread(place, &written, "Point p", &["x"], |start| {
                apart(start, &written)
            }));
            all += 1;
        }
    }
    assert_none(&wrong, all);
}

/// TypeScript's type of what a lambda returns stands before its `=>`, and may have some of its own.
#[test]
fn a_return_type_after_the_list_is_no_second_error_and_the_arrow_after_it_is_the_lambdas() {
    let places = [
        (Entry::Body, "b(l.map(§ => g(1)))\ny = 2\n"),
        (Entry::Body, "l.forEach(§ => {\n  g(1)\n}, 2)\ny = 2\n"),
        (Entry::Body, "x = § => ({ a: 1 })\ny = 2\n"),
    ];
    let mut wrong = Vec::new();
    let mut all = 0;
    for place in places {
        // A type's name alone in parentheses is no parameter, so the `=>` after it isn't its own.
        // One that may be left out is.
        for ty in types().chain(["(Todo)", "(a?: string) => void"]) {
            for (parts, names) in PARTS {
                for parameter in [parts.to_owned(), format!("{parts}: Todo")] {
                    let written = format!("({parameter}): {ty}");
                    wrong.extend(misread(place, &written, "(Point p)", &names, |start| {
                        apart(start + 1, &parameter)
                    }));
                    all += 1;
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// Types with a part or a close missing.
const UNFINISHED: [&str; 16] = [
    "Props<{ a: string }",
    "Props<Map<string, A>",
    "Props<{ a: string",
    "Props<() => { a: string }",
    "Props<",
    "{ a: string",
    "{ a: string }[",
    "[A, B",
    "A |",
    "A extends B ?",
    "A extends B ? C",
    "() =>",
    "typeof",
    "keyof",
    "new",
    "<T",
];

/// The `)` after the type is the list's, whatever the type still lacks.
#[test]
fn an_unfinished_type_ends_at_the_lists_close() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for place in PLACES {
        if !place.1.contains("§)") {
            continue;
        }
        for ty in UNFINISHED {
            for (parts, names) in PARTS {
                let written = format!("{parts}: {ty}");
                wrong.extend(misread(place, &written, "Point p", &names, |start| {
                    apart(start, &written)
                }));
                all += 1;
            }
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_parameters_with_a_function_type_and_type_arguments_after_their_parts() {
    let input = concat!(
        "function void f({ a }: () => void) { }\n",
        "function void g([b]: ({ c }: { c: string }) => { d: string }, number n) { h(n) }\n",
        "function void i() { l.map(({ e }: Map<string, { f: string }[]>) => e) }\n",
        "record R { string s }\n",
    );
    let over = |written: &str| apart(at(input, written, 0).start, written);
    assert_parse(
        "parameters_with_types_after_their_parts",
        Entry::File,
        input,
        &[
            over("{ a }: () => void"),
            over("[b]: ({ c }: { c: string }) => { d: string }"),
            over("{ e }: Map<string, { f: string }[]>"),
        ],
    );
}
