//! A bare name in front of a `:` in braces. "In braces, a bare name in front of a `:` is always a name, never a
//! variable" (Language specification → Expressions → Literals), so it's never looked up. Whether it's a field's
//! name or a mistake is for the types to say. Every value is looked up as ever: the one behind the `:`, a key in
//! parentheses and a longer key.

use laros_diagnostics::messages::{F006, F009, F010};

use crate::{
    Expected, assert_errors, assert_no_errors, error, not_laros, unknown, unknown_function,
    unknown_or_text,
};

/// The file `lib/a.lr`: the imports of a package's types, and a function whose block is `body`.
fn file(body: &str) -> String {
    format!(
        "import {{ Tool, make }} from \"some-package\"\nfunction void f(string k) {{\n{body}}}\n"
    )
}

/// Alone, beside another bare key, a quoted one, a string with a hole and a number, and in braces in braces.
#[test]
fn a_bare_key_that_no_name_in_scope_has_is_no_name_error() {
    for body in [
        "  Tool a = { mode: 1 }\n",
        "  Tool a = { mode: 1, count: 2 }\n",
        "  Tool a = { mode: 1, \"function\": 2 }\n",
        "  Tool a = { \"function\": 2, mode: 1 }\n",
        "  Tool a = { mode: 1, \"function\": 2, count: 3 }\n",
        "  Tool a = { deep: { mode: 1, \"function\": 2 } }\n",
        "  Tool a = { deep: { \"function\": 2, mode: 1 }, \"class\": 3 }\n",
        "  Tool a = { \"class\": { deep: [{ mode: 1, \"function\": 2 }] } }\n",
        "  make({ mode: 1, \"function\": 2 })\n",
        "  make(1, options: { \"function\": 2, mode: 1 })\n",
        "  make(() => { mode: 1, \"function\": 2 })\n",
        "  Map<string, number> a = { mode: 1, \"b@{k}\": 2 }\n",
        "  Map<number, number> a = { 2: 3, mode: 1 }\n",
    ] {
        assert_no_errors(&[("lib/a.lr", &file(body))]);
    }
}

#[test]
fn a_value_beside_a_bare_key_is_looked_up_and_so_is_a_key_that_is_a_value() {
    let body = concat!(
        "  Tool a = { mode: «nope», \"function\": «other» }\n",
        "  Tool b = { «prior».mode: 1, \"function\": k }\n",
        "  Tool c = { «work»(k): 1, \"function\": 2 }\n",
        "  Map<string, number> d = { («missing»): 1, (k): 2 }\n",
        "  Map<string, number> e = { \"a\": 1, («lost»): 2 }\n",
    );
    assert_errors(
        &[("lib/a.lr", &file(body))],
        &[
            unknown_or_text("nope"),
            unknown_or_text("other"),
            unknown("prior", None),
            unknown_function("work"),
            unknown("missing", None),
            unknown("lost", None),
        ],
    );
}

/// The file `lib/a.lr` with three keys that something out of reach has as its name, each written by `key`: a
/// variable declared further down, a parameter behind the default that reads it, and two of JavaScript's.
fn keys_named_like_something_out_of_reach(key: impl Fn(&str) -> String) -> String {
    let mode = key("mode");
    [
        "import { Tool, make } from \"some-package\"\n",
        "function void below() {\n",
        &format!("  make({{ {mode}: 1, 2: 2 }})\n"),
        "  string mode = \"a\"\n",
        "}\n",
        &format!(
            "function void after(Tool a = {{ {mode}: 1, 2: 2 }}, string mode = \"a\") {{ }}\n"
        ),
        "function void replaced() {\n",
        &format!("  make({{ {}: 1, {}: 2 }})\n", key("document"), key("Date")),
        "}\n",
    ]
    .concat()
}

#[test]
fn a_bare_key_has_no_error_for_a_name_out_of_reach_and_one_in_parentheses_has() {
    let bare = keys_named_like_something_out_of_reach(str::to_owned);
    assert_no_errors(&[("lib/a.lr", &bare)]);

    let values = keys_named_like_something_out_of_reach(|key| format!("(«{key}»)"));
    assert_errors(
        &[("lib/a.lr", &values)],
        &[
            error(F006 {
                name: "mode",
                line: "4",
            }),
            error(F009 {
                name: "a",
                later: "mode",
            }),
            not_laros("document").rewritten_to_do("dom.document"),
            not_laros("Date"),
        ],
    );
}

/// A component whose first value is set by calling `first`, which calls `second`, which gives
/// back `result`, above the component's own `mode`.
fn component_that_builds(result: &str) -> String {
    format!(
        concat!(
            "import {{ Tool }} from \"some-package\"\n",
            "component C() {{\n",
            "  function Tool first() {{ return second() }}\n",
            "  Tool t = «first»()\n",
            "  mut string mode = \"a\"\n",
            "  function Tool second() {{ return {} }}\n",
            "  <p>@{{mode}} @{{t.id}}</p>\n",
            "}}\n",
        ),
        result
    )
}

fn reads_mode_below() -> Expected {
    error(F010 {
        name: "t",
        function: "first",
        later: "mode",
    })
}

/// "Every value the function reads, itself or through the functions it calls, must be declared
/// above the initializer" (Components, pages and layouts → The body, rule 4), and a bare key reads nothing.
#[test]
fn an_initializer_that_calls_for_a_bare_key_reads_no_value() {
    for result in [
        "{ mode: 1 }",
        "{ mode: 1, \"function\": 2 }",
        "{ mode: 1, 2: 2 }",
        "{ deep: { mode: 1, 2: 2 }, \"function\": 2 }",
    ] {
        let source = component_that_builds(result).replace(['«', '»'], "");
        assert_no_errors(&[("components/c.component.lr", &source)]);
    }
}

#[test]
fn an_initializer_that_calls_for_a_value_in_braces_reads_it() {
    for result in [
        "{ mode: mode }",
        "{ mode: mode, \"function\": 2 }",
        "{ mode: 1, \"function\": mode }",
        "{ (mode): 1 }",
        "{ (mode): 1, \"function\": 2 }",
        "{ \"function\": { (mode): 1, 2: 2 } }",
    ] {
        assert_errors(
            &[("components/c.component.lr", &component_that_builds(result))],
            &[reads_mode_below()],
        );
    }
}
