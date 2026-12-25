//! A name declared nowhere is one error at the name, in every place where a value can be written
//! (Language specification → Declarations → Scope). Each place is checked alone, in a line of
//! its own, so a place whose code isn't looked at fails here.

use crate::{assert_errors, no_type, unknown};

/// Asserts that `file`, with each of `lines` in place of its `LINE`, has an `F007` at each marked
/// name, which is always `zzz`, and no other error.
#[track_caller]
fn assert_undeclared(path: &str, file: &str, lines: &[&str]) {
    for line in lines {
        let marks = line.matches('«').count();
        assert!(marks > 0, "{line}");
        println!("{line}");
        assert_errors(
            &[(path, &file.replacen("LINE", line, 1))],
            &vec![unknown("zzz", None); marks],
        );
    }
}

/// A function with a value of each kind in scope.
const FUNCTION: &str = concat!(
    "record R { number a }\n",
    "function number g(number b) { return b }\n",
    "function void f(number n, List<number> l, R r, boolean c) {\n",
    "  LINE\n",
    "}\n",
);

#[test]
fn an_undeclared_name_in_a_value_is_one_error_whatever_the_value() {
    assert_undeclared(
        "lib/a.lr",
        FUNCTION,
        &[
            "number x = «zzz»",
            "number x = («zzz»)",
            "number x = l[«zzz»]",
            "number x = «zzz»[0]",
            "number x = -«zzz»",
            "boolean x = !«zzz»",
            "number x = «zzz»?",
            "number x = «zzz» + 1",
            "number x = 1 + «zzz»",
            "boolean x = c && «zzz»",
            "number x = «zzz» ?? «zzz»",
            "boolean x = «zzz» is R",
            "number x = if («zzz») 1 else 2",
            "number x = if (c) «zzz» else 2",
            "number x = if (c) 1 else «zzz»",
            "number x = if (c) { g(«zzz») } else { g(1); «zzz» }",
            "number x = match («zzz») { _ => 1 }",
            "number x = match (n) { 1 => «zzz»; _ => «zzz» }",
            "number x = match (n) { 1 => { g(«zzz») }; _ => 2 }",
            "number x = g(«zzz»)",
            "number x = g(b: «zzz»)",
            "number x = «zzz»(1)",
            "number x = «zzz».a",
            "number x = «zzz».b(1)",
            "number x = l.map(«zzz»)",
            "List<number> x = [1, «zzz»]",
            "Map<string, number> x = { \"k\": «zzz» }",
            "Map<number, number> x = { («zzz»): 1 }",
            "R x = R { a: «zzz» }",
            "R x = { a: «zzz» }",
            "string x = \"a @{«zzz»} b @{«zzz»}\"",
            "List<number> x = l.map((number b) => «zzz»)",
            "l.map((number b) => { g(«zzz») })",
        ],
    );
}

#[test]
fn an_undeclared_name_in_a_statement_is_one_error_whatever_the_statement() {
    assert_undeclared(
        "lib/a.lr",
        FUNCTION,
        &[
            "«zzz»",
            "«zzz» = 1",
            "«zzz» += 1",
            "«zzz».a = 1",
            "mut number x = «zzz»",
            "if («zzz») { g(1) }",
            "if (c) { g(«zzz») }",
            "if (c) { g(1) } else { g(«zzz») }",
            "if (c) { g(1) } else if («zzz») { g(«zzz») }",
            "while («zzz») { g(«zzz») }",
            "for (number b of «zzz») { g(«zzz») }",
            "return «zzz»",
            "raise «zzz»",
            "g(l[0] ?? raise «zzz»)",
            "match («zzz») { 1 => g(«zzz»); _ => g(2) }",
            "function void h(number b = «zzz») { g(«zzz») }",
            "after(«zzz») { g(«zzz») }",
            "every(«zzz») { g(«zzz») }",
        ],
    );
    assert_undeclared(
        "lib/a.test.lr",
        "function number g(number b) { return b }\ntest \"a\" {\n  LINE\n}\n",
        &["mock g => «zzz»", "assert(«zzz»)", "g(«zzz»)"],
    );
    assert_undeclared(
        "lib/a.server.lr",
        FUNCTION,
        &[
            "after response { g(«zzz») }",
            "after response { mut number x = «zzz» }",
        ],
    );
}

/// A component, with what only its body and its markup hold.
#[test]
fn an_undeclared_name_in_a_component_is_one_error_wherever_it_stands() {
    assert_undeclared(
        "components/c.component.lr",
        concat!(
            "function number g(number b) { return b }\n",
            "component D(number d) { <b>d</b> }\n",
            "component C(number n, List<number> l, boolean c) {\n",
            "  LINE\n",
            "  <i>end</i>\n",
            "}\n",
        ),
        &[
            "mut number x = «zzz»",
            "derived number x = «zzz»",
            "source number x = «zzz»",
            "url mut number x = «zzz»",
            "local mut number x = «zzz»",
            "mount number x = «zzz» cleanup { g(«zzz») }",
            "effect { g(«zzz») } cleanup { g(«zzz») }",
            "function void h() { g(«zzz») }",
            "<p>@{«zzz»}</p>",
            "<p title=@{«zzz»}>a</p>",
            "<p title=\"a @{«zzz»}\">a</p>",
            "<p class:on=@{«zzz»}>a</p>",
            "<p on:click=@{() => g(«zzz»)}>a</p>",
            "<D d=@{«zzz»} />",
            "<p>@if («zzz») { <b>a</b> }</p>",
            "<p>@if (c) { <b>@{«zzz»}</b> } else { <b>@{«zzz»}</b> }</p>",
            "<p>@if (c) { <b>a</b> } else if («zzz») { <b>b</b> }</p>",
            "<p>@for (number b of «zzz»; key b) { <b>@{«zzz»}</b> }</p>",
            "<p>@for (number b of l; key «zzz») { <b>a</b> }</p>",
            "<p>@match («zzz») { 1 => { <b>@{«zzz»}</b> }; _ => { <b>a</b> } }</p>",
        ],
    );
}

/// "Each kind of declaration that gives a name" its type (Declarations): an unknown type is one
/// error at the type, whichever of a component's declarations holds it.
#[test]
fn an_undeclared_type_is_one_error_at_every_declaration_of_a_component() {
    for line in [
        "«Zzz» x = make()",
        "mut «Zzz» x = make()",
        "derived «Zzz» x = make()",
        "source «Zzz» x = make()",
        "url mut «Zzz» x = make()",
        "mount «Zzz» x = make() cleanup { x.stop() }",
        "ref «Zzz» x",
        "List<«Zzz»> x = make()",
        "function «Zzz» h() { return make() }",
        "function void h(«Zzz» x) { }",
        "boolean x = make() is List<«Zzz»>",
        "<p>@for («Zzz» x of make(); key x) { <b>a</b> }</p>",
    ] {
        println!("{line}");
        let file = concat!(
            "import { make } from \"maker\"\n",
            "component C() {\n",
            "  LINE\n",
            "  <i>end</i>\n",
            "}\n",
        )
        .replacen("LINE", line, 1);
        assert_errors(&[("components/c.component.lr", &file)], &[no_type("Zzz")]);
    }
}
