//! "A name with parentheses and a block after it is checked the same way, against the words that take
//! both, in Laros and in this table" (Language specification → Statements → Statements of other
//! languages): `iff (a) { 1 } else { 2 }`, as a statement or in a value's place, is one error at the
//! word, and never a second one that nothing declares it.
//!
//! The other tests are the other way round: a function, a parameter or a variable of your own with such
//! a name has no error, called or read as any other.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, assert_undeclared, error};

/// The functions that the bodies below call.
const FUNCTIONS: &str = concat!(
    "function void save() { }\n",
    "function void show(number n) { }\n",
);

/// The one error of a word that's near to `keyword`.
fn near(word: &str, keyword: &str) -> Expected {
    error(
        Code::S159,
        &format!("Laros has no `{word}`"),
        &format!("Did you mean `{keyword}`?"),
    )
}

/// The one error of another language's `switch`, with the word as it's written.
fn no_switch(word: &str) -> Expected {
    error(
        Code::S159,
        &format!("Laros has no `{word}`"),
        "Write `match (s) { … }` instead.",
    )
}

#[test]
fn a_misspelled_keyword_with_a_block_is_one_error_and_is_not_undeclared() {
    let forms = [
        ("iff", " (a) { 1 } else { 2 }", near("iff", "if")),
        (
            "mtach",
            " (s) { \"a\" => 1; _ => 2 }",
            near("mtach", "match"),
        ),
        ("evry", "(5s) { save() }", near("evry", "every")),
        ("aftr", "(5s) { save() }", near("aftr", "after")),
        ("swich", " (s) { \"a\" => 1; _ => 2 }", no_switch("swich")),
        (
            "swich",
            " (s) { case \"a\": 1; default: 2 }",
            no_switch("swich"),
        ),
        (
            "switch",
            " (s) {\n    case \"a\": return 1;\n    default: return 2;\n  }",
            no_switch("switch"),
        ),
    ];
    let places = [
        "number n = §\n  show(n)",
        "show(§)",
        "§\n  save()",
        "if (a) { § }",
        "names.forEach((string name) => { § })",
    ];
    for (word, rest, expected) in &forms {
        for place in places {
            let code = place.replace('§', &format!("«{word}»{rest}"));
            println!("{code}");
            let text = format!(
                "function void f(boolean a, string s, List<string> names) {{\n  {code}\n}}\n{FUNCTIONS}"
            );
            assert_errors(&[("lib/a.lr", &text)], std::slice::from_ref(expected));
        }
    }
}

#[test]
fn a_misspelled_if_after_an_else_is_one_error_and_is_not_undeclared() {
    for code in [
        "if (a) { save() } else «iff» (b) { save() }",
        "if (a) { save() } else «iff» (b) { save() } else { show(1) }",
        "if (a) {\n    save()\n  }\n  else «iff» (b) {\n    save()\n  }",
    ] {
        let text = format!("function void f(boolean a, boolean b) {{\n  {code}\n}}\n{FUNCTIONS}");
        assert_errors(&[("lib/a.lr", &text)], &[near("iff", "if")]);
    }
}

/// Functions whose names are near to a keyword that takes parentheses and a block.
const NEAR: &str = concat!(
    "function boolean iff(boolean a) { return a }\n",
    "function number evry(Duration d) { return 1 }\n",
    "function number swich(string s) { return 1 }\n",
);

/// Calls of the functions above: alone, as an argument, in the parentheses of a statement with a block,
/// and above a statement that has one.
const CALLS: [&str; 18] = [
    "iff(a)",
    "iff (a)",
    "swich(s)",
    "evry(5s)\n  save()",
    "iff(a)\n  if (a) { save() }",
    "evry(5s)\n  every(5s) { save() }",
    "swich(s)\n  match (s) { \"a\" => save(); _ => show(2) }",
    "show(evry(5s))",
    "show(swich(s))\n  while (a) { save() }",
    "boolean b = iff(a)\n  if (b) { save() }",
    "number n = swich(s)\n  match (n) { 1 => save(); _ => show(2) }",
    "if (iff(a)) { save() }",
    "if (iff(a)) { save() } else if (iff(!a)) { show(1) } else { show(2) }",
    "while (iff(a)) { save() }",
    "match (swich(s)) { 1 => save(); _ => show(2) }",
    "for (string name of [s]) { show(swich(name)) }",
    "number n = if (iff(a)) evry(5s) else swich(s)\n  show(n)",
    "[s].forEach((string name) => { swich(name) })",
];

/// A function with each of the `CALLS`, below what it calls.
fn calls() -> String {
    let functions = CALLS
        .iter()
        .enumerate()
        .map(|(nth, code)| format!("function void f{nth}(boolean a, string s) {{\n  {code}\n}}\n"));
    functions.collect()
}

#[test]
fn a_function_named_like_a_keyword_is_called_with_no_error_in_its_own_file() {
    let text = format!("{NEAR}{FUNCTIONS}{}", calls());
    assert_no_errors(&[("lib/a.lr", &text)]);
}

#[test]
fn an_imported_function_named_like_a_keyword_is_called_with_no_error() {
    let text = format!(
        "import {{ iff, evry, swich }} from \"./b\"\n{FUNCTIONS}{}",
        calls()
    );
    assert_no_errors(&[("lib/a.lr", &text), ("lib/b.lr", NEAR)]);
}

#[test]
fn a_function_named_like_a_keyword_is_called_with_no_error_in_a_component() {
    let text = format!(
        concat!(
            "{}{}",
            "component A(boolean a, string s) {{\n",
            "  boolean b = iff(a)\n",
            "  derived number n = swich(s)\n",
            "  every(evry(5s) * 1s) {{ save() }}\n",
            "  effect {{ iff(a) }}\n",
            "  effect {{ show(n) }} cleanup {{ swich(s) }}\n",
            "  mount number m = swich(s)\n",
            "  mount number o = evry(5s) cleanup {{ show(o) }}\n",
            "  <p on:click=@{{() => {{ iff(b) }}}}>@{{swich(s)}}</p>\n",
            "  <div>@if (iff(a)) {{ <p>a</p> }}</div>\n",
            "}}\n",
        ),
        NEAR, FUNCTIONS
    );
    assert_no_errors(&[("components/a.component.lr", &text)]);
}

#[test]
fn a_parameter_or_a_variable_named_like_a_keyword_is_read_and_called_with_no_error() {
    let text = format!(
        concat!(
            "{}",
            "function void read(boolean iff, number evry, string swich) {{\n",
            "  if (iff) {{ save() }}\n",
            "  boolean b = !iff\n",
            "  show(evry)\n",
            "  show(if (b) evry + 1 else 2)\n",
            "  match (swich) {{ \"a\" => save(); _ => show(1) }}\n",
            "}}\n",
            "function void call(\n",
            "  (boolean) => boolean iff,\n",
            "  (Duration) => number evry,\n",
            "  (string) => number swich,\n",
            ") {{\n",
            "  iff(true)\n",
            "  if (iff(true)) {{ save() }}\n",
            "  show(evry(5s))\n",
            "  number n = swich(\"a\")\n",
            "  if (n > 1) {{ save() }}\n",
            "}}\n",
            "function void declare(boolean a) {{\n",
            "  (boolean) => boolean iff = (boolean b) => b\n",
            "  mut number evry = 1\n",
            "  evry += 1\n",
            "  iff(a)\n",
            "  if (iff(a)) {{ show(evry) }}\n",
            "}}\n",
        ),
        FUNCTIONS
    );
    assert_no_errors(&[("lib/a.lr", &text)]);
}

/// Functions named like a statement of another language, which "aren't keywords, so a function of yours
/// may have one as its name" (Statements of other languages).
const BORROWED: &str = concat!(
    "function void loop() { }\n",
    "function boolean unless(boolean a) { return !a }\n",
    "function boolean until(boolean a, () => void run) {\n  run()\n  return a\n}\n",
);

/// Each use of them, marked: undeclared, it's an error there, so name lookup does read it.
#[test]
fn a_function_named_loop_unless_or_until_is_used_with_no_error_where_it_is_declared() {
    let code = concat!(
        "function void f(boolean a, boolean b) {\n",
        "  «loop»()\n",
        "  «unless»(a)\n",
        "  «until»(a, () => { «loop»() })\n",
        "  if (a) { «loop»() } else if («unless»(b)) { «loop»() }\n",
        "  while (!«unless»(a)) { «loop»() }\n",
        "  while (true) { «loop»(); if (!a) { break } }\n",
        "  match («until»(a, «loop»)) { true => «loop»(); false => «unless»(b) }\n",
        "}\n",
    );
    assert_undeclared(&[("lib/a.lr", code)]);
    let declared = format!("{BORROWED}{}", code.replace(['«', '»'], ""));
    assert_no_errors(&[("lib/a.lr", &declared)]);
}
