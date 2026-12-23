//! Braces that hold a quoted key and a bare one. "Where a type from an npm package is expected,
//! braces build that package's object … A field whose name is a reserved word is written quoted
//! there, beside the bare ones: `{ mode: Payment, "function": tool }`. So where a key is a string,
//! a bare key that names nothing in scope is an error only once the expected type is known to be
//! a map" (Language specification → Expressions → Literals), and name resolution knows no types.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error, unknown};

/// The file `lib/a.lr`: the imports of a package's types, and a function whose block is `body`.
fn file(body: &str) -> String {
    format!(
        "import {{ Tool, make }} from \"some-package\"\nfunction void f(string k) {{\n{body}}}\n"
    )
}

#[test]
fn a_bare_key_beside_a_quoted_one_may_be_a_packages_field() {
    for body in [
        "  Tool a = { mode: 1, \"function\": 2 }\n",
        "  Tool a = { \"function\": 2, mode: 1 }\n",
        "  Tool a = { mode: 1, \"function\": 2, count: 3 }\n",
        "  Tool a = { deep: { mode: 1, \"function\": 2 } }\n",
        "  Tool a = { deep: { \"function\": 2, mode: 1 }, \"class\": 3 }\n",
        "  Tool a = { \"class\": { deep: [{ mode: 1, \"function\": 2 }] } }\n",
        "  make({ mode: 1, \"function\": 2 })\n",
        "  make(1, options: { \"function\": 2, mode: 1 })\n",
        "  make(() => { mode: 1, \"function\": 2 })\n",
    ] {
        assert_no_errors(&[("lib/a.lr", &file(body))]);
    }
}

/// Only the key may be the package's: a value beside it is looked up as ever, and so is what a
/// longer key reads.
#[test]
fn a_value_beside_a_quoted_key_is_still_looked_up() {
    let body = concat!(
        "  Tool a = { mode: «nope», \"function\": «other» }\n",
        "  Tool b = { «prior».mode: 1, \"function\": k }\n",
        "  Tool c = { «work»(k): 1, \"function\": 2 }\n",
    );
    assert_errors(
        &[("lib/a.lr", &file(body))],
        &[
            unknown("nope", None),
            unknown("other", None),
            unknown("prior", None),
            unknown("work", None),
        ],
    );
}

/// With no string among its keys, a bare one is a map's, unless every key is bare: those are an
/// object's fields.
#[test]
fn an_unknown_key_of_a_map_with_no_quoted_key_is_an_error() {
    let body = concat!(
        "  Map<number, number> a = { «mode»: 1, 2: 3 }\n",
        "  Map<number, number> b = { 2: 3, «mode»: 1 }\n",
        "  Tool c = { \"function\": { «mode»: 1, 2: 3 } }\n",
        "  Tool d = { mode: 1, count: 2 }\n",
    );
    assert_errors(
        &[("lib/a.lr", &file(body))],
        &[
            unknown("mode", None),
            unknown("mode", None),
            unknown("mode", None),
        ],
    );
}

/// "A string here" is a field's name written out. One with a hole in it is worked out as the code
/// runs, which no field's name is, so its braces are a map's.
#[test]
fn a_string_with_a_hole_is_no_fields_name() {
    let body = concat!(
        "  Map<string, number> a = { «mode»: 1, \"b${k}\": 2 }\n",
        "  Map<string, number> b = { \"b${k}\": 2, «mode»: 1 }\n",
        "  Tool c = { mode: 1, \"b${k}\": 2, \"function\": 3 }\n",
    );
    assert_errors(
        &[("lib/a.lr", &file(body))],
        &[unknown("mode", None), unknown("mode", None)],
    );
}

/// The file `lib/a.lr` whose braces hold the key `mode` and one beside it, `beside`. Each place
/// has something named `mode` that the key can't mean.
fn keys_that_no_name_in_scope_answers(beside: &str, mark: impl Fn(&str) -> String) -> String {
    let mode = mark("mode");
    [
        "import { Tool, make } from \"some-package\"\n",
        "function void below() {\n",
        &format!("  make({{ {mode}: 1, {beside}: 2 }})\n"),
        "  string mode = \"a\"\n",
        "}\n",
        &format!(
            "function void after(Tool a = {{ {mode}: 1, {beside}: 2 }}, string mode = \"a\") {{ }}\n"
        ),
        "function void replaced() {\n",
        &format!(
            "  make({{ {}: 1, {}: 2, {beside}: 3 }})\n",
            mark("document"),
            mark("Date")
        ),
        "}\n",
    ]
    .concat()
}

/// Each error a bare key has where the braces are surely a map is held back beside a quoted key:
/// a name declared further down, a parameter after the default that reads it, and a name of
/// JavaScript's.
#[test]
fn a_key_that_could_be_a_field_has_no_error_for_a_name_out_of_reach_either() {
    let plain = keys_that_no_name_in_scope_answers("\"function\"", str::to_owned);
    assert_no_errors(&[("lib/a.lr", &plain)]);

    let marked = keys_that_no_name_in_scope_answers("2", |key| format!("«{key}»"));
    let replaced = |name: &str, fix: &str| {
        error(
            Code::F008,
            &format!("Laros has no `{name}`"),
            &format!("Use {fix}."),
        )
    };
    assert_errors(
        &[("lib/a.lr", &marked)],
        &[
            error(
                Code::F006,
                "`mode` isn't declared yet: it's declared below, at lib/a.lr:4",
                "Move its declaration above this line.",
            ),
            error(
                Code::F009,
                "the default of `a` reads `mode`, a parameter written after it",
                "Move `mode` before `a`, or work the value out in the body.",
            ),
            replaced("document", "`dom.document`"),
            replaced("Date", "`time.now()` and the date types"),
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
    error(
        Code::F010,
        "`t` is set by calling first, which calls second, which reads `mode`, declared below",
        "Move `mode` above `t`.",
    )
}

/// "Every value the function reads, itself or through the functions it calls, must be declared
/// above the initializer" (Components, pages and layouts → The body, rule 4), and a key that may
/// be a field reads nothing for certain.
#[test]
fn an_initializer_that_calls_for_a_key_that_could_be_a_field_reads_no_value() {
    let source = component_that_builds("{ mode: 1, \"function\": 2 }").replace(['«', '»'], "");
    assert_no_errors(&[("components/c.component.lr", &source)]);
}

/// A read beside the key that is surely one is the error it always was, and so is the key of
/// braces that are surely a map.
#[test]
fn an_initializer_that_calls_for_a_certain_read_of_the_value_below_is_an_error() {
    for result in [
        "{ mode: mode, \"function\": 2 }",
        "{ mode: 1, \"function\": mode }",
        "{ mode: 1, 2: 2 }",
        "{ mode: { mode: 1, 2: 2 }, \"function\": 2 }",
    ] {
        assert_errors(
            &[("components/c.component.lr", &component_that_builds(result))],
            &[reads_mode_below()],
        );
    }
}
