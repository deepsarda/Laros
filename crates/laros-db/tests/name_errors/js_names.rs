//! The names of JavaScript that Laros replaces, wherever they're reached (Language specification
//! → Modules → Replaced JavaScript built-ins, rules 1 to 3), `self` outside an `impl` (Types →
//! Interfaces, rule 2), and which names are close enough to a short one to be offered (Compiler →
//! Diagnostics → A nearest name).

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error, no_type, unknown};

fn replaced(name: &str, fix: &str) -> Expected {
    error(
        Code::F008,
        &format!("Laros has no `{name}`"),
        &format!("Use {fix}."),
    )
}

fn nothing_for(name: &str) -> Expected {
    error(
        Code::F035,
        &format!("Laros has no `{name}`, and needs nothing in its place"),
        "Write this code without it.",
    )
}

fn date() -> Expected {
    replaced("Date", "`time.now()` and the date types")
}

fn fetch() -> Expected {
    replaced(
        "fetch",
        "`http` on a server, or `http.browser` in the browser",
    )
}

/// "The cases of a union your file declares or imports are yours too: with `union Token =
/// Number(number n) | End`, `Number(1)` is that case. For a case of any other union, write the
/// union's name before it".
#[test]
fn a_case_of_a_union_the_file_declares_or_imports_is_no_javascript_name() {
    assert_errors(
        &[
            (
                "lib/b.lr",
                "union Tok = JSON(string s) | Error\nunion Other = Date | Proxy\n",
            ),
            (
                "lib/a.lr",
                concat!(
                    "import { Tok } from \"./b\"\n",
                    "import * as lib from \"./b\"\n",
                    "union Token = Number(number n) | End\n",
                    "function void f() {\n",
                    "  Token a = Number(1)\n",
                    "  Tok b = JSON(\"1\")\n",
                    "  Tok c = Error\n",
                    "  log.info(«Date», «Proxy», a, b, c, lib)\n",
                    "}\n",
                ),
            ),
        ],
        // A union of a file imported whole isn't one the file imports.
        &[date(), nothing_for("Proxy")],
    );
}

/// "Laros's own unions have two such cases, `Error` of `LogLevel` and `Symbol` of `MoneyDisplay`.
/// Written bare, … each is a case … `Error("x")` and `Symbol.iterator` still get this section's
/// error."
#[test]
fn a_case_of_laross_own_union_is_a_javascript_name_only_when_called_or_read_from() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "function void f(Money<Inr> m) {\n",
                "  log.info(Error, Symbol, format.money(m, display: Symbol))\n",
                "  log.info(«Error»(\"x\"), «Symbol».iterator, «Symbol»(\"x\"))\n",
                "}\n",
            ),
        )],
        &[
            replaced("Error", "`Result`, `?` and `panic`"),
            nothing_for("Symbol"),
            nothing_for("Symbol"),
        ],
    );
}

/// "The browser's own objects don't have them either …, so `dom.window.fetch(...)` gets the same
/// error as the bare form", at the name.
#[test]
fn a_javascript_name_reached_through_dom_is_the_same_error_at_the_name() {
    assert_errors(
        &[(
            "lib/a.component.lr",
            concat!(
                "component C(dom.«Date» a, dom.HTMLElement b, dom.window.«Date» c) {\n",
                "  <button on:click=@{() => dom.window.«fetch»(\"/x\")}>a</button>\n",
                "  <button on:click=@{() => dom.«fetch»(\"/x\")}>a</button>\n",
                "  <button on:click=@{() => dom.window.window.«fetch»(\"/x\")}>a</button>\n",
                "  <button on:click=@{() => dom.window.«setTimeout»(1)}>a</button>\n",
                "  <button on:click=@{() => dom.window.«eval»(\"1\")}>a</button>\n",
                "}\n",
            ),
        )],
        &[
            date(),
            date(),
            fetch(),
            fetch(),
            fetch(),
            replaced(
                "setTimeout",
                "`after(500ms) { ... }` to run code once, or `every(...)` to repeat",
            ),
            nothing_for("eval"),
        ],
    );
}

#[test]
fn what_dom_has_and_what_the_file_declares_are_no_error() {
    assert_no_errors(&[
        (
            "lib/a.component.lr",
            concat!(
                "component C() {\n",
                "  <button on:click=@{() => dom.document.title}>a</button>\n",
                "  <button on:click=@{() => dom.window.confirm(\"1\")}>a</button>\n",
                "  <button on:click=@{() => dom.navigator.clipboard.writeText(\"x\")}>a</button>\n",
                "}\n",
            ),
        ),
        // A name of the file's own takes the module's place, and its members are its own.
        (
            "lib/a.lr",
            "function void f(string dom) { log.info(dom.window.fetch) }\n",
        ),
        (
            "lib/b.lr",
            "function void fetch() { }\nfunction void f() { fetch() }\n",
        ),
    ]);
}

/// "Inside `impl`, `self` is the value the method was called on. Anywhere else, `self` is a
/// compile error".
#[test]
fn self_is_an_error_outside_an_impl_wherever_it_is_written() {
    let outside = error(
        Code::F039,
        "`self` is written only inside an impl, where it's the value the method was called on",
        "Take the value as a parameter instead.",
    );
    for (path, marked) in [
        ("lib/a.lr", "function string f() { return «self».id }\n"),
        ("lib/a.lr", "function void f(string x = «self».id) { }\n"),
        ("lib/a.lr", "function void f() { log.info(() => «self») }\n"),
        ("lib/a.lr", "number n = «self»\n"),
        ("lib/a.lr", "record R { number n = «self».m }\n"),
        ("lib/a.lr", "test \"x\" { log.info(«self») }\n"),
        ("lib/a.component.lr", "component C() { <p>@{«self»}</p> }\n"),
        ("lib/a.store.lr", "store S { mut number n = «self» }\n"),
    ] {
        assert_errors(&[(path, marked)], std::slice::from_ref(&outside));
    }
    assert_no_errors(&[(
        "lib/a.lr",
        concat!(
            "record Todo { string id }\n",
            "interface Named { function string name() }\n",
            "impl Named for Todo { function string name() { return self.id } }\n",
            "impl Todo { function void g(string a = self.id) { log.info(() => self.id, a) } }\n",
        ),
    )]);
}

/// "A one-letter name takes only itself in the other letter case or a longer name, so an unknown
/// `x` never suggests `y`."
#[test]
fn an_unknown_one_letter_name_is_offered_no_other_letter() {
    assert_errors(
        &[(
            "lib/a.lr",
            "function void f(number y) { log.info(«x», y) }\nfunction T g<T>(«U» a) { return a }\n",
        )],
        &[unknown("x", None), no_type("U")],
    );
    assert_errors(
        &[(
            "lib/a.lr",
            "function void f(number y, number x1) { log.info(«x», y, x1) }\nfunction Q g<Q>(«q» a) { return a }\n",
        )],
        &[
            unknown("x", Some("x1")),
            error(
                Code::F034,
                "no type named q is declared or imported",
                "Check the spelling, or import it: import { q } from \"…\". Did you mean Q?",
            ),
        ],
    );
}
