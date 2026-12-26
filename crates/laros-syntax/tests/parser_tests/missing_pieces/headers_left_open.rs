//! A header whose `)` is missing: "`(` is never closed" at that `(`, and `laros fix` writes the `)` in front
//! of the block's `{`. "An unclosed `(` … closes there, with an error at the `(`" (Compiler → 10. The
//! front end → The parser → Recovery, rule 2), so the block and all behind it stay.

use super::said;
use super::{Fix, assert_all_right, wrong_errors, wrong_in};
use crate::Entry;

/// Headers with their block, whose `(` is marked, and the same with their `)`.
const HEADERS_OF_A_BODY: [[&str; 2]; 17] = [
    ["if «(»count > 1 {\n  g()\n}", "if (count > 1) {\n  g()\n}"],
    ["if «(»count > 1 { g() }", "if (count > 1) { g() }"],
    ["if «(»count > 1{ g() }", "if (count > 1){ g() }"],
    [
        "if «(»a {\n  g()\n} else {\n  h()\n}",
        "if (a) {\n  g()\n} else {\n  h()\n}",
    ],
    [
        "if (a) { g() } else if «(»b { h() }",
        "if (a) { g() } else if (b) { h() }",
    ],
    ["if «(»f(a) { g() }", "if (f(a)) { g() }"],
    ["if «(»(a || b) && c { g() }", "if ((a || b) && c) { g() }"],
    ["if «(»l[0] { g() }", "if (l[0]) { g() }"],
    ["if «(»a == \"b\" { g() }", "if (a == \"b\") { g() }"],
    [
        "if «(»a <!-- a note --> { g() }",
        "if (a) <!-- a note --> { g() }",
    ],
    ["while «(»count > 1 { g() }", "while (count > 1) { g() }"],
    [
        "for «(»number n of xs { g(n) }",
        "for (number n of xs) { g(n) }",
    ],
    [
        "for «(»number n of f(xs) {\n  g(n)\n}",
        "for (number n of f(xs)) {\n  g(n)\n}",
    ],
    [
        "match «(»a { 1 => g(); _ => h() }",
        "match (a) { 1 => g(); _ => h() }",
    ],
    [
        "x = match «(»a {\n  1 => 2\n  _ => 3\n}",
        "x = match (a) {\n  1 => 2\n  _ => 3\n}",
    ],
    ["after«(»5s { g() }", "after(5s) { g() }"],
    [
        "function void save«(»number n { g(n) }",
        "function void save(number n) { g(n) }",
    ],
];

const HEADERS_OF_A_FILE: [[&str; 2]; 8] = [
    [
        "function void f«(»number a {\n  g(a)\n}",
        "function void f(number a) {\n  g(a)\n}",
    ],
    [
        "function void f«(» {\n  g()\n}",
        "function void f() {\n  g()\n}",
    ],
    [
        "function void f«(»number a, string b {\n  g(a)\n}",
        "function void f(number a, string b) {\n  g(a)\n}",
    ],
    [
        "function void f«(»List<number> a {\n  g(a)\n}",
        "function void f(List<number> a) {\n  g(a)\n}",
    ],
    [
        "function void f«(»number a = 1 {\n  g(a)\n}",
        "function void f(number a = 1) {\n  g(a)\n}",
    ],
    [
        "component C«(»string a {\n  <p>@{a}</p>\n}",
        "component C(string a) {\n  <p>@{a}</p>\n}",
    ],
    [
        "page P«(»string id {\n  <p>@{id}</p>\n}",
        "page P(string id) {\n  <p>@{id}</p>\n}",
    ],
    [
        "layout L«(»Markup children {\n  <p>@{children}</p>\n}",
        "layout L(Markup children) {\n  <p>@{children}</p>\n}",
    ],
];

const HEADERS_OF_A_PAGE: [[&str; 2]; 6] = [
    ["@if «(»open { <p>a</p> }", "@if (open) { <p>a</p> }"],
    [
        "@if «(»open {\n  <p>a</p>\n}",
        "@if (open) {\n  <p>a</p>\n}",
    ],
    [
        "@if (a) { <p>a</p> } else if «(»b { <p>b</p> }",
        "@if (a) { <p>a</p> } else if (b) { <p>b</p> }",
    ],
    [
        "@for «(»Todo t of todos; key t.id { <p>a</p> }",
        "@for (Todo t of todos; key t.id) { <p>a</p> }",
    ],
    [
        "@match «(»a { 1 => <p>a</p>; _ => <p>b</p> }",
        "@match (a) { 1 => <p>a</p>; _ => <p>b</p> }",
    ],
    ["@if «(»f(a) { <p>a</p> }", "@if (f(a)) { <p>a</p> }"],
];

#[track_caller]
fn assert_the_paren_is_the_one_error(entry: Entry, headers: &[[&str; 2]], behind: &str) {
    let place = format!("§\n{behind}");
    assert_all_right(headers.iter().map(|[wrong, right]| {
        let says = said::never_closed("(");
        wrong_in((entry, &place), (wrong, right), &says, Fix::To(right))
    }));
}

#[test]
fn a_header_of_a_body_without_its_closing_one_is_one_error_at_its_opening_one() {
    assert_the_paren_is_the_one_error(Entry::Body, &HEADERS_OF_A_BODY, "number y = 2\n");
}

#[test]
fn a_header_of_a_file_without_its_closing_one_is_one_error_at_its_opening_one() {
    assert_the_paren_is_the_one_error(Entry::File, &HEADERS_OF_A_FILE, "record R { string s }\n");
}

#[test]
fn a_header_of_a_page_without_its_closing_one_is_one_error_at_its_opening_one() {
    assert_the_paren_is_the_one_error(Entry::Content, &HEADERS_OF_A_PAGE, "<p>c</p>");
}

/// Laros allows a block's `{` on the line below, so the gap is known there too.
#[test]
fn a_header_with_its_blocks_brace_on_the_line_below_is_one_error_at_its_opening_one() {
    let behind = "\n{ g() }\nnumber y = 2\n";
    let headers = ["if (count > 1)", "while (a)", "for (number n of xs)"];
    assert_all_right(headers.map(|right| {
        let wrong = right.replace('(', "«(»").replace(')', "");
        let wrong = format!("{wrong}{behind}");
        let says = said::never_closed("(");
        wrong_errors(Entry::Body, &wrong, &says, Fix::Any)
    }));
}

/// The gap is on a line below the bracket's, and the `{` stands behind other code on its line.
#[test]
fn a_header_over_several_lines_is_one_error_at_its_opening_one_and_the_fix_is_at_the_gap() {
    let headers = [
        [
            "if «(»a &&\n    b {\n  g()\n}",
            "if (a &&\n    b) {\n  g()\n}",
        ],
        ["if «(»\n  a {\n  g()\n}", "if (\n  a) {\n  g()\n}"],
        [
            "for «(»number n\n  of xs { g(n) }",
            "for (number n\n  of xs) { g(n) }",
        ],
    ];
    assert_the_paren_is_the_one_error(Entry::Body, &headers, "number y = 2\n");
    let headers = [[
        "function void f«(»\n  number a,\n  number b {\n  g(a)\n}",
        "function void f(\n  number a,\n  number b) {\n  g(a)\n}",
    ]];
    assert_the_paren_is_the_one_error(Entry::File, &headers, "record R { string s }\n");
}

/// The `)` is there, and the sign in front of it is what doesn't fit.
#[test]
fn a_sign_that_fits_in_no_header_is_marked_itself_and_no_bracket_is_missing() {
    let cases = [
        ("if (a«:» b) { g() }\n", "`:`"),
        ("while (a«:» b) { g() }\n", "`:`"),
        ("after(x«:» 5s) { g() }\n", "`:`"),
    ];
    assert_all_right(
        cases.map(|(text, found)| {
            wrong_errors(Entry::Body, text, &said::does_not_fit(found), Fix::No)
        }),
    );
}
