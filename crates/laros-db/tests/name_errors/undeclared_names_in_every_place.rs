//! A name declared nowhere is one error at the name, in every place where a value can be written
//! (Language specification → Declarations → Scope). Each place is checked alone, in a line of
//! its own, so a place whose code isn't looked at fails here.

use laros_diagnostics::{NoteId, messages::F007};

use crate::{
    Expected, assert_errors, error, no_type, unknown, unknown_function, unknown_or_text,
    variable_to_make,
};

/// Asserts that `file`, with each of `lines` in place of its `LINE`, has an `F007` at each marked
/// name and no other error. The names say what the advice is about: `zzz` is a value, `word` may be a text
/// without its quotes, `call` is called, `made` gets its first value, and `more` is counted up.
#[track_caller]
fn assert_undeclared(path: &str, file: &str, lines: &[&str]) {
    for line in lines {
        let names = line
            .split('«')
            .skip(1)
            .filter_map(|rest| rest.split_once('»'));
        let expected: Vec<Expected> = names
            .map(|(name, _)| match name {
                "zzz" => unknown(name, None),
                "word" => unknown_or_text(name),
                "call" => unknown_function(name),
                "made" => error(variable_to_make(name))
                    .inserting("number ", name)
                    .that_some_mean(),
                "more" => error(F007::VariableToChange {
                    name,
                    r#where: NoteId::OnALineAbove,
                    r#type: "number",
                    value: "0",
                }),
                _ => panic!("{name}"),
            })
            .collect();
        assert!(!expected.is_empty(), "{line}");
        println!("{line}");
        assert_errors(&[(path, &file.replacen("LINE", line, 1))], &expected);
    }
}

/// A function with a value of each kind in scope. `g` logs, so a call of it may stand alone.
const FUNCTION: &str = concat!(
    "record R { number a }\n",
    "function number g(number b) { log.debug(\"g\"); return b }\n",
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
            "number x = if (c) «word» else 2",
            "number x = if (c) 1 else «word»",
            "number x = if (c) { g(«word») } else { g(1); «zzz» }",
            "number x = match («zzz») { _ => 1 }",
            "number x = match (n) { 1 => «zzz»; _ => «zzz» }",
            "number x = match (n) { 1 => { g(«word») }; _ => 2 }",
            "number x = g(«word»)",
            "number x = g(b: «word»)",
            "number x = «call»(1)",
            "number x = «zzz».a",
            "number x = «zzz».b(1)",
            "number x = l.map(«word»)",
            "List<number> x = [1, «word»]",
            "Map<string, number> x = { \"k\": «word» }",
            "Map<number, number> x = { («zzz»): 1 }",
            "R x = R { a: «word» }",
            "R x = { a: «word» }",
            "string x = \"a @{«zzz»} b @{«zzz»}\"",
            "List<number> x = l.map((number b) => «zzz»)",
            "l.map((number b) => { g(«word») })",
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
            "«made» = 1",
            "«more» += 1",
            "«zzz».a = 1",
            "mut number x = «zzz»",
            "if («zzz») { g(1) }",
            "if (c) { g(«word») }",
            "if (c) { g(1) } else { g(«word») }",
            "if (c) { g(1) } else if («zzz») { g(«word») }",
            "while («zzz») { g(«word») }",
            "for (number b of «zzz») { g(«word») }",
            "return «word»",
            "raise «zzz»",
            "g(l[0] ?? raise «zzz»)",
            "match («zzz») { 1 => g(«word»); _ => g(2) }",
            "function void h(number b = «zzz») { g(«word») }",
            "after(«zzz») { g(«word») }",
            "every(«zzz») { g(«word») }",
        ],
    );
    assert_undeclared(
        "lib/a.test.lr",
        "function number g(number b) { return b }\ntest \"a\" {\n  LINE\n}\n",
        &["mock g => «zzz»", "assert(«zzz»)", "g(«word»)"],
    );
    assert_undeclared(
        "lib/a.server.lr",
        FUNCTION,
        &[
            "after response { g(«word») }",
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
            "mount string x = «word»",
            "mount number x = «zzz»",
            "mount number x = «zzz» cleanup { g(«word») }",
            "effect { g(«word») } cleanup { g(«word») }",
            "function void h() { g(«word») }",
            "<p>@{«zzz»}</p>",
            "<p title=@{«word»}>a</p>",
            "<p title=\"a @{«zzz»}\">a</p>",
            "<p class:on=@{«zzz»}>a</p>",
            "<p on:click=@{() => g(«word»)}>a</p>",
            "<D d=@{«word»} />",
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
